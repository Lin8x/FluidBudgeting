//! Replicated store: an operation log merged with field-level last-writer-wins.
//!
//! * Every change is an [`Op`] with a unique id and an HLC timestamp, so applying the
//!   same op twice is a no-op (duplicate delivery is harmless).
//! * Each field keeps the value with the highest HLC. If two devices changed the same
//!   field without seeing each other's edit, the losing value is kept as a [`Conflict`]
//!   for the user to resolve. Nothing is ever silently dropped.
//! * Deletes are tombstones. An edit that races a delete is kept, and shown as a
//!   conflict, so the user can restore the item.

use crate::hlc::Hlc;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Action {
    /// Set one field. `base` is the HLC of the value the author saw when editing.
    Set {
        field: String,
        value: Value,
        #[serde(default)]
        base: Option<Hlc>,
    },
    Delete {
        #[serde(default)]
        base: Option<Hlc>,
    },
    Restore,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Op {
    pub id: String,
    pub hlc: Hlc,
    /// Entity kind, e.g. `account`, `txn`, `category`.
    pub kind: String,
    pub entity: String,
    #[serde(flatten)]
    pub action: Action,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FieldVal {
    pub value: Value,
    pub hlc: Hlc,
    #[serde(default)]
    pub base: Option<Hlc>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Entity {
    pub fields: BTreeMap<String, FieldVal>,
    #[serde(default)]
    pub deleted: Option<Hlc>,
    #[serde(default)]
    pub deleted_base: Option<Hlc>,
    #[serde(default)]
    pub restored: Option<Hlc>,
}

impl Entity {
    pub fn is_live(&self) -> bool {
        match (self.deleted, self.restored) {
            (None, _) => true,
            (Some(d), Some(r)) => r > d,
            (Some(_), None) => false,
        }
    }
    pub fn to_json(&self, id: &str) -> Value {
        let mut m = Map::new();
        m.insert("id".into(), Value::String(id.to_string()));
        for (k, v) in &self.fields {
            m.insert(k.clone(), v.value.clone());
        }
        Value::Object(m)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Conflict {
    /// Id of the losing op; stable on every device.
    pub id: String,
    pub kind: String,
    pub entity: String,
    /// `None` for an edit that raced a delete.
    pub field: Option<String>,
    pub kept: Value,
    pub other: Value,
    pub other_hlc: Hlc,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Store {
    pub node: u64,
    pub clock: Hlc,
    /// kind -> id -> entity
    pub entities: BTreeMap<String, BTreeMap<String, Entity>>,
    /// Local ops not yet acknowledged by the sync server (durable outbox).
    pub outbox: Vec<Op>,
    pub conflicts: BTreeMap<String, Conflict>,
    /// Server cursor for incremental pulls.
    #[serde(default)]
    pub cursor: u64,
}

/// Concurrent if the later edit was made without having seen the earlier one.
fn concurrent(earlier: Hlc, later_base: Option<Hlc>) -> bool {
    later_base.is_none_or(|b| b < earlier)
}

impl Store {
    pub fn new(node: u64) -> Self {
        Store { node, clock: Hlc::new(node), ..Default::default() }
    }

    pub fn get(&self, kind: &str, id: &str) -> Option<&Entity> {
        self.entities.get(kind)?.get(id)
    }

    pub fn live(&self, kind: &str) -> impl Iterator<Item = (&String, &Entity)> {
        self.entities.get(kind).into_iter().flat_map(|m| m.iter()).filter(|(_, e)| e.is_live())
    }

    pub fn list_json(&self, kind: &str) -> Vec<Value> {
        self.live(kind).map(|(id, e)| e.to_json(id)).collect()
    }

    fn new_op(&mut self, now_ms: u64, kind: &str, entity: &str, action: Action) -> Op {
        let hlc = self.clock.tick(now_ms);
        let id = format!("{:012x}-{:04x}-{:016x}-{}", hlc.ms, hlc.c, hlc.n, crate::rand_hex(4));
        Op { id, hlc, kind: kind.into(), entity: entity.into(), action }
    }

    /// Local edit of several fields. Only changed fields produce ops.
    pub fn set(&mut self, now_ms: u64, kind: &str, id: &str, patch: &Map<String, Value>) -> Vec<Op> {
        let mut ops = Vec::new();
        for (field, value) in patch {
            if field == "id" {
                continue;
            }
            let cur = self.get(kind, id).and_then(|e| e.fields.get(field));
            if cur.map(|c| &c.value) == Some(value) {
                continue;
            }
            let base = cur.map(|c| c.hlc);
            // An edit always sorts after the value it replaced, even if that value came
            // from a device whose clock runs ahead.
            if let Some(b) = base {
                if b > self.clock {
                    self.clock.ms = b.ms;
                    self.clock.c = b.c;
                }
            }
            let op = self.new_op(now_ms, kind, id, Action::Set { field: field.clone(), value: value.clone(), base });
            self.apply_inner(&op);
            self.outbox.push(op.clone());
            ops.push(op);
        }
        ops
    }

    pub fn delete(&mut self, now_ms: u64, kind: &str, id: &str) -> Op {
        let base = self.get(kind, id).and_then(|e| e.fields.values().map(|f| f.hlc).max());
        if let Some(b) = base {
            if b > self.clock {
                self.clock.ms = b.ms;
                self.clock.c = b.c;
            }
        }
        let op = self.new_op(now_ms, kind, id, Action::Delete { base });
        self.apply_inner(&op);
        self.outbox.push(op.clone());
        op
    }

    pub fn restore(&mut self, now_ms: u64, kind: &str, id: &str) -> Op {
        let op = self.new_op(now_ms, kind, id, Action::Restore);
        self.apply_inner(&op);
        self.outbox.push(op.clone());
        op
    }

    /// Apply ops received from another device. Idempotent and order-independent.
    pub fn apply_remote(&mut self, ops: &[Op], now_ms: u64) {
        for op in ops {
            self.clock.recv(op.hlc, now_ms);
            self.apply_inner(op);
        }
    }

    fn apply_inner(&mut self, op: &Op) {
        let ent = self.entities.entry(op.kind.clone()).or_default().entry(op.entity.clone()).or_default();
        match &op.action {
            Action::Set { field, value, base } => {
                // Edit racing a delete: keep the edit and surface it.
                if let Some(d) = ent.deleted {
                    if !ent.is_live() && ent.deleted_base.is_none_or(|b| b < op.hlc) {
                        let cid = format!("{}:{}:del:{}.{}.{:x}", op.kind, op.entity, d.ms, d.c, d.n);
                        self.conflicts.insert(
                            cid.clone(),
                            Conflict {
                                id: cid,
                                kind: op.kind.clone(),
                                entity: op.entity.clone(),
                                field: None,
                                kept: Value::String("deleted".into()),
                                other: ent
                                    .to_json(&op.entity)
                                    .as_object()
                                    .map(|m| {
                                        let mut m = m.clone();
                                        m.insert(field.clone(), value.clone());
                                        Value::Object(m)
                                    })
                                    .unwrap_or(Value::Null),
                                other_hlc: op.hlc,
                            },
                        );
                    }
                }
                let incoming = FieldVal { value: value.clone(), hlc: op.hlc, base: *base };
                match ent.fields.get(field) {
                    None => {
                        ent.fields.insert(field.clone(), incoming);
                    }
                    Some(cur) if cur.hlc == op.hlc => {} // duplicate delivery
                    Some(cur) => {
                        let (winner, loser) = if op.hlc > cur.hlc { (incoming, cur.clone()) } else { (cur.clone(), incoming) };
                        if winner.value != loser.value && concurrent(loser.hlc, winner.base) {
                            let cid = format!("{}:{}:{}:{}.{}.{:x}", op.kind, op.entity, field, loser.hlc.ms, loser.hlc.c, loser.hlc.n);
                            self.conflicts.entry(cid.clone()).or_insert(Conflict {
                                id: cid,
                                kind: op.kind.clone(),
                                entity: op.entity.clone(),
                                field: Some(field.clone()),
                                kept: winner.value.clone(),
                                other: loser.value.clone(),
                                other_hlc: loser.hlc,
                            });
                        }
                        ent.fields.insert(field.clone(), winner);
                    }
                }
            }
            Action::Delete { base } => {
                if ent.deleted.is_none_or(|d| op.hlc > d) {
                    ent.deleted = Some(op.hlc);
                    ent.deleted_base = *base;
                    // Edits this delete never saw are kept as a conflict.
                    let unseen = ent.fields.values().filter(|f| base.is_none_or(|b| b < f.hlc)).max_by_key(|f| f.hlc);
                    if let (Some(f), true) = (unseen, ent.restored.is_none_or(|r| r < op.hlc)) {
                        let d = op.hlc;
                        let cid = format!("{}:{}:del:{}.{}.{:x}", op.kind, op.entity, d.ms, d.c, d.n);
                        let other_hlc = f.hlc;
                        self.conflicts.insert(
                            cid.clone(),
                            Conflict {
                                id: cid,
                                kind: op.kind.clone(),
                                entity: op.entity.clone(),
                                field: None,
                                kept: Value::String("deleted".into()),
                                other: ent.to_json(&op.entity),
                                other_hlc,
                            },
                        );
                    }
                }
            }
            Action::Restore => {
                if ent.restored.is_none_or(|r| op.hlc > r) {
                    ent.restored = Some(op.hlc);
                }
            }
        }
    }

    /// Resolve a conflict by choosing a value (the kept one or the other one).
    pub fn resolve(&mut self, now_ms: u64, conflict_id: &str, take_other: bool) -> Vec<Op> {
        let Some(c) = self.conflicts.remove(conflict_id) else { return vec![] };
        if !take_other {
            return vec![];
        }
        match c.field {
            Some(f) => {
                let mut m = Map::new();
                m.insert(f, c.other);
                self.set(now_ms, &c.kind, &c.entity, &m)
            }
            None => vec![self.restore(now_ms, &c.kind, &c.entity)],
        }
    }

    /// Mark outbox ops as delivered.
    pub fn ack(&mut self, ids: &[String]) {
        self.outbox.retain(|o| !ids.contains(&o.id));
    }

    /// Every op needed to rebuild this store from scratch (for a new device or a full backup).
    pub fn snapshot_ops(&self) -> Vec<Op> {
        let mut ops = Vec::new();
        for (kind, m) in &self.entities {
            for (id, e) in m {
                for (f, v) in &e.fields {
                    ops.push(Op {
                        id: format!("s-{}-{}-{}-{}", kind, id, f, v.hlc.ms),
                        hlc: v.hlc,
                        kind: kind.clone(),
                        entity: id.clone(),
                        action: Action::Set { field: f.clone(), value: v.value.clone(), base: v.base },
                    });
                }
                if let Some(d) = e.deleted {
                    ops.push(Op {
                        id: format!("s-{kind}-{id}-del"),
                        hlc: d,
                        kind: kind.clone(),
                        entity: id.clone(),
                        action: Action::Delete { base: e.deleted_base },
                    });
                }
                if let Some(r) = e.restored {
                    ops.push(Op { id: format!("s-{kind}-{id}-res"), hlc: r, kind: kind.clone(), entity: id.clone(), action: Action::Restore });
                }
            }
        }
        ops
    }

    /// Drop tombstoned entities older than `before_ms` once every device has synced past them.
    pub fn purge_tombstones(&mut self, before_ms: u64) {
        for m in self.entities.values_mut() {
            m.retain(|_, e| e.is_live() || e.deleted.is_none_or(|d| d.ms >= before_ms));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn patch(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    fn sync(a: &mut Store, b: &mut Store, now: u64) {
        let ao = a.outbox.clone();
        let bo = b.outbox.clone();
        b.apply_remote(&ao, now);
        a.apply_remote(&bo, now);
        a.outbox.clear();
        b.outbox.clear();
    }

    #[test]
    fn two_devices_offline_converge_and_keep_conflict() {
        let mut a = Store::new(1);
        let mut b = Store::new(2);
        a.set(100, "txn", "t1", &patch(json!({"amount": -500, "payee": "Cafe"})));
        sync(&mut a, &mut b, 100);
        // Both edit the same field offline.
        a.set(200, "txn", "t1", &patch(json!({"payee": "Cafe Blue"})));
        b.set(210, "txn", "t1", &patch(json!({"payee": "Blue Cafe", "memo": "latte"})));
        sync(&mut a, &mut b, 300);
        assert_eq!(a.get("txn", "t1").unwrap().to_json("t1"), b.get("txn", "t1").unwrap().to_json("t1"));
        assert_eq!(a.get("txn", "t1").unwrap().fields["payee"].value, json!("Blue Cafe"));
        assert_eq!(a.conflicts.len(), 1);
        assert_eq!(b.conflicts.len(), 1);
        assert_eq!(a.conflicts.values().next().unwrap().other, json!("Cafe Blue"));
        assert_eq!(a.conflicts.keys().next(), b.conflicts.keys().next());
    }

    #[test]
    fn sequential_edits_are_not_conflicts() {
        let mut a = Store::new(1);
        let mut b = Store::new(2);
        a.set(100, "txn", "t1", &patch(json!({"payee": "A"})));
        sync(&mut a, &mut b, 100);
        b.set(200, "txn", "t1", &patch(json!({"payee": "B"})));
        sync(&mut a, &mut b, 200);
        assert!(a.conflicts.is_empty() && b.conflicts.is_empty());
        assert_eq!(a.get("txn", "t1").unwrap().fields["payee"].value, json!("B"));
    }

    #[test]
    fn delete_vs_edit_keeps_the_edit() {
        let mut a = Store::new(1);
        let mut b = Store::new(2);
        a.set(100, "txn", "t1", &patch(json!({"payee": "A"})));
        sync(&mut a, &mut b, 100);
        a.delete(200, "txn", "t1");
        b.set(210, "txn", "t1", &patch(json!({"payee": "edited"})));
        sync(&mut a, &mut b, 300);
        for s in [&a, &b] {
            assert!(!s.get("txn", "t1").unwrap().is_live());
            assert_eq!(s.conflicts.len(), 1);
            assert_eq!(s.get("txn", "t1").unwrap().fields["payee"].value, json!("edited"));
        }
        let cid = a.conflicts.keys().next().unwrap().clone();
        let ops = a.resolve(400, &cid, true);
        b.apply_remote(&ops, 400);
        assert!(a.get("txn", "t1").unwrap().is_live());
        assert!(b.get("txn", "t1").unwrap().is_live());
    }

    #[test]
    fn duplicate_and_reordered_delivery() {
        let mut a = Store::new(1);
        a.set(100, "c", "x", &patch(json!({"name": "1"})));
        a.set(200, "c", "x", &patch(json!({"name": "2"})));
        let ops = a.outbox.clone();
        let mut b = Store::new(2);
        let mut rev = ops.clone();
        rev.reverse();
        b.apply_remote(&rev, 300);
        b.apply_remote(&ops, 300);
        b.apply_remote(&ops, 300);
        assert_eq!(b.get("c", "x").unwrap().fields["name"].value, json!("2"));
        assert!(b.conflicts.is_empty());
    }

    #[test]
    fn clock_skew_does_not_lose_later_edits() {
        let mut a = Store::new(1);
        let mut b = Store::new(2);
        // Device A's clock is a year in the future.
        let future = 365 * 86_400_000u64;
        a.set(future, "c", "x", &patch(json!({"name": "from-future"})));
        sync(&mut a, &mut b, 1000);
        b.set(2000, "c", "x", &patch(json!({"name": "after"})));
        sync(&mut a, &mut b, 2000);
        // B saw A's value (base set), so its later edit wins on both, without conflict.
        assert_eq!(a.get("c", "x").unwrap().fields["name"].value, json!("after"));
        assert_eq!(b.get("c", "x").unwrap().fields["name"].value, json!("after"));
    }

    #[test]
    fn restart_mid_sync_replays_outbox() {
        let mut a = Store::new(1);
        a.set(100, "c", "x", &patch(json!({"name": "1"})));
        let saved = serde_json::to_string(&a).unwrap();
        // "Crash" before the server acked: reload, outbox is still there.
        let mut a2: Store = serde_json::from_str(&saved).unwrap();
        assert_eq!(a2.outbox.len(), 1);
        let mut server = Store::new(9);
        server.apply_remote(&a2.outbox, 200);
        server.apply_remote(&a2.outbox, 200); // resent after restart
        a2.ack(&[a2.outbox[0].id.clone()]);
        assert!(a2.outbox.is_empty());
        assert_eq!(server.get("c", "x").unwrap().fields["name"].value, json!("1"));
    }

    #[test]
    fn snapshot_rebuilds_identical_state() {
        let mut a = Store::new(1);
        a.set(100, "c", "x", &patch(json!({"name": "1", "color": "red"})));
        a.delete(150, "c", "x");
        a.set(160, "c", "y", &patch(json!({"name": "y"})));
        let mut b = Store::new(2);
        b.apply_remote(&a.snapshot_ops(), 200);
        assert_eq!(serde_json::to_value(&a.entities).unwrap(), serde_json::to_value(&b.entities).unwrap());
    }
}
