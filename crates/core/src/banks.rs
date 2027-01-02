//! Banks you already use, worked out from your accounts, so adding another account starts from
//! them instead of from scratch. Nothing extra is stored: it follows the accounts themselves.

use crate::acct_types;
use crate::ledger::Ledger;
use crate::model::*;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Default, Serialize)]
pub struct SavedBank {
    /// The linked app's id when there is one, else the bank's name in lowercase.
    pub id: String,
    pub name: String,
    /// Linked app id, or "" for a bank without one.
    pub link: String,
    /// Connections that keep accounts here up to date: simplefin, snaptrade.
    pub sources: Vec<String>,
    pub accounts: usize,
    /// Types of the accounts here, most used first.
    pub types: Vec<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct Saved {
    /// Most accounts first, then by name.
    pub banks: Vec<SavedBank>,
    /// Types you use at any bank or none, most used first.
    pub types: Vec<String>,
}

fn by_use(counts: BTreeMap<&'static str, usize>) -> Vec<String> {
    let mut v: Vec<_> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v.into_iter().map(|(t, _)| t.to_string()).collect()
}

/// The link whose name or id matches what the account calls its bank.
fn link_named<'a>(links: &'a [Link], institution: &str) -> Option<&'a Link> {
    let i = institution.trim().to_lowercase();
    links.iter().find(|k| !i.is_empty() && (k.id == i || k.name.to_lowercase() == i))
}

pub fn saved(l: &Ledger) -> Saved {
    let links: Vec<Link> = l.list(LINK);
    let mut banks: BTreeMap<String, (SavedBank, BTreeMap<&'static str, usize>)> = BTreeMap::new();
    let mut types: BTreeMap<&'static str, usize> = BTreeMap::new();
    for a in l.accounts().iter().filter(|a| !a.archived) {
        // Only types you confirmed: a guess shouldn't become a suggestion.
        let ty = acct_types::get(&a.subtype).map(|t| t.id);
        if let Some(t) = ty {
            *types.entry(t).or_default() += 1;
        }
        let link = links.iter().find(|k| !a.link.is_empty() && k.id == a.link).or_else(|| link_named(&links, &a.institution));
        let name = link.map(|k| k.name.clone()).unwrap_or_else(|| a.institution.trim().to_string());
        if name.is_empty() {
            continue;
        }
        let id = link.map(|k| k.id.clone()).unwrap_or_else(|| name.to_lowercase());
        let (b, t) = banks.entry(id.clone()).or_default();
        if b.id.is_empty() {
            *b = SavedBank { id, name, link: link.map(|k| k.id.clone()).unwrap_or_default(), ..Default::default() };
        }
        b.accounts += 1;
        if matches!(a.source.as_str(), "simplefin" | "snaptrade") && !b.sources.contains(&a.source) {
            b.sources.push(a.source.clone());
        }
        if let Some(x) = ty {
            *t.entry(x).or_default() += 1;
        }
    }
    let mut banks: Vec<SavedBank> = banks.into_values().map(|(b, t)| SavedBank { types: by_use(t), ..b }).collect();
    banks.sort_by(|a, b| b.accounts.cmp(&a.accounts).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Saved { banks, types: by_use(types) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_accounts_into_banks_and_ranks_types() {
        let mut l = Ledger::with_defaults(1, 1);
        let add = |l: &mut Ledger, id: &str, institution: &str, link: &str, source: &str, subtype: &str, archived: bool| {
            let a = Account {
                id: id.into(),
                name: id.into(),
                institution: institution.into(),
                link: link.into(),
                source: source.into(),
                subtype: subtype.into(),
                archived,
                ..Default::default()
            };
            l.put(2, ACCOUNT, id, &a);
        };
        // The same bank, as the connection names it, by link alone, and by name alone.
        add(&mut l, "a", "ALLY BANK", "ally", "simplefin", "hysa", false);
        add(&mut l, "b", "", "ally", "", "hysa", false);
        add(&mut l, "c", "Ally", "", "", "checking", false);
        // A bank with no linked app, in two spellings.
        add(&mut l, "d", "Harbor Credit Union", "", "simplefin", "checking", false);
        add(&mut l, "e", "harbor credit union ", "", "", "", false);
        // No bank, and one that's archived.
        add(&mut l, "f", "", "", "", "vehicle", false);
        add(&mut l, "g", "Old Bank", "", "", "cd", true);

        let s = saved(&l);
        let ids: Vec<_> = s.banks.iter().map(|b| (b.id.as_str(), b.name.as_str(), b.accounts)).collect();
        assert_eq!(ids, [("ally", "Ally", 3), ("harbor credit union", "Harbor Credit Union", 2)]);
        assert_eq!(s.banks[0].types, ["hysa", "checking"]);
        assert_eq!(s.banks[0].sources, ["simplefin"]);
        assert_eq!((s.banks[1].link.as_str(), s.banks[1].types.len()), ("", 1), "an unconfirmed type isn't suggested");
        assert_eq!(s.types, ["checking", "hysa", "vehicle"]);
    }

    #[test]
    fn deleting_the_last_account_drops_the_bank() {
        let mut l = Ledger::with_defaults(1, 1);
        assert!(saved(&l).banks.is_empty());
        l.put(2, ACCOUNT, "a", &Account { institution: "Harbor".into(), ..Default::default() });
        assert_eq!(saved(&l).banks.len(), 1);
        l.delete(3, ACCOUNT, "a");
        assert!(saved(&l).banks.is_empty());
    }
}
