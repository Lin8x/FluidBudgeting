<script lang="ts">
  // The live picture beside each onboarding step (see views/Onboarding.svelte). Decorative:
  // everything it shows is also said in words on the left, so it is hidden from screen readers.
  import { money } from "../lib/format";
  import { t } from "../lib/i18n";
  import { countUp } from "../lib/motion";
  import Icon from "./Icon.svelte";

  let {
    step, short, bio, preview, via, conn, accounts, mix, takeHome, goal, targetMinor, saveMonthly, summary, mark = $bindable(),
  }: {
    step: string; short: boolean; bio: { busy: boolean; on: boolean; name: string }; preview: any; via: string; conn: string; accounts: any[];
    mix: { needs: number; wants: number; save: number }; takeHome: number; goal: string; targetMinor: number; saveMonthly: number; summary: string[]; mark?: HTMLElement;
  } = $props();

  const whole = (v: number) => money(v, { cents: false });
  const cents = (v: number) => money(v, { cents: true });
  // Widths and arcs start at zero and grow once drawn.
  let shown = $state(false);
  $effect(() => {
    step;
    shown = false;
    const id = requestAnimationFrame(() => requestAnimationFrame(() => (shown = true)));
    return () => cancelAnimationFrame(id);
  });
  const sal = $derived(preview?.salary);
  const verdictColor = $derived(sal ? ({ comfortable: "var(--good)", okay: "var(--good)", tight: "var(--warn)", short: "var(--bad)" } as Record<string, string>)[sal.verdict] : "var(--track)");
  const months = $derived(saveMonthly > 0 && targetMinor > 0 ? Math.max(1, Math.ceil(targetMinor / saveMonthly)) : 0);
  const when = $derived(months ? new Date(new Date().getFullYear(), new Date().getMonth() + months, 1).toLocaleDateString(undefined, { month: "short", year: "numeric" }) : "");
  const parts = $derived([
    { k: "needs", v: mix.needs, c: "var(--series-1)" },
    { k: "wants", v: mix.wants, c: "var(--series-2)" },
    { k: "save", v: mix.save, c: "var(--series-3)" },
  ]);
</script>

<div class="vis">
  {#if step === "welcome"}
    <div class="hero">
      <svg viewBox="0 0 400 300">
        <defs>
          <clipPath id="ob-jar"><rect x="40" y="30" width="320" height="240" rx="28" /></clipPath>
          <linearGradient id="ob-liq" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2ed3a0" /><stop offset="1" stop-color="#14a37c" /></linearGradient>
        </defs>
        <rect x="40" y="30" width="320" height="240" rx="28" fill="var(--card)" />
        <g clip-path="url(#ob-jar)">
          <rect class="grow" x="112" y="140" width="44" height="90" rx="8" fill="var(--accent)" />
          <rect class="grow" x="178" y="100" width="44" height="130" rx="8" fill="var(--accent)" style="animation-delay:120ms" />
          <rect class="grow" x="244" y="64" width="44" height="166" rx="8" fill="var(--accent)" style="animation-delay:240ms" />
          <path class="wave slow" d="M0 222q50-18 100 0t100 0 100 0 100 0 100 0 100 0V300H0z" fill="#2ed3a0" />
          <path class="wave" d="M0 230q50-16 100 0t100 0 100 0 100 0 100 0 100 0V300H0z" fill="url(#ob-liq)" />
        </g>
      </svg>
      <span class="float" style="left:-4%;top:12%;animation-delay:0s,300ms"><i style="background:var(--good)"></i>{t("ob.pic.pay")}</span>
      <span class="float" style="right:-2%;top:42%;animation-delay:-2s,500ms"><i style="background:var(--series-1)"></i>{t("ob.pic.rent")}</span>
      <span class="float" style="left:8%;bottom:4%;animation-delay:-4s,700ms"><i style="background:var(--series-3)"></i>{t("ob.pic.saved")}</span>
    </div>
  {:else if step === "unlock"}
    <div class="scan" class:busy={bio.busy} class:ok={bio.on}>
      {#if bio.on}
        <svg width="96" height="96" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"><circle class="draw" pathLength="1" cx="10" cy="10" r="8" /><path class="draw" pathLength="1" d="M6.2 10.4 8.8 13l5-5.6" style="animation-delay:.25s" /></svg>
      {:else}<Icon name="fingerprint" size={96} />{/if}
    </div>
    <p class="cap">{bio.on ? t("ob.bioOn", { name: bio.name }) : bio.busy ? t("ob.pic.touch") : t("ob.pic.faster")}</p>
  {:else if step === "about"}
    <p class="cap faint">{t("ob.pic.unlocks")}</p>
    <div class="cards">
      <div class="pv" class:off={!sal}>
        <span class="pi"><Icon name="chart" /></span>
        <span>
          <small>{t("ob.pic.salary")}</small>
          {#if sal}<b>{t("ob.verdict." + sal.verdict)}</b> <small class="inl">{t("ob.pic.takeHome", { amount: whole(sal.take_home.monthly) })}</small>
            <span class="meter"><i style:width="{shown ? Math.min(100, (sal.take_home.monthly / Math.max(sal.high * 1.3, 1)) * 100) : 0}%" style:background={verdictColor}></i><u style:left="{(sal.average / Math.max(sal.high * 1.3, 1)) * 100}%"></u></span>
          {:else}<b>{t("ob.pic.addIncome")}</b>{/if}
        </span>
      </div>
      <div class="pv" class:off={!preview?.rent}>
        <span class="pi"><Icon name="house" /></span>
        <span>
          <small>{t("ob.pic.local")}</small>
          {#if preview?.rent}<b class="num" use:countUp={{ value: preview.rent, format: whole }}></b> <small class="inl">{t("ob.pic.rentIn", { place: preview.place })}</small>
            <small>{t("ob.pic.prices", { pct: Math.abs(Math.round(preview.price_index - 100)), dir: preview.price_index >= 100 ? t("ob.pic.above") : t("ob.pic.below") })}</small>
          {:else}<b>{t("ob.pic.pickCity")}</b>{/if}
        </span>
      </div>
      <div class="pv" class:off={!preview?.age_known}>
        <span class="pi"><Icon name="trend" /></span>
        <span>
          <small>{t("ob.pic.mix")}</small>
          <b>{t("ob.pic.mixValue", { stocks: preview?.stocks ?? 75, bonds: preview?.bonds ?? 25 })}</b>
          <span class="meter"><i style:width="{shown ? (preview?.stocks ?? 0) : 0}%" style:background="var(--series-1)"></i></span>
        </span>
      </div>
    </div>
  {:else if step === "connect"}
    <div class="pipe" class:busy={conn === "busy"}>
      <span class="node"><Icon name={via === "file" ? "import" : via === "hand" ? "edit" : "bank"} size={28} /></span>
      <span class="lane"><i></i><i></i><i></i></span>
      <span class="node"><Icon name="lock" size={28} /></span>
      <span class="lane"><i></i><i></i><i></i></span>
      <span class="node" class:ok={conn === "done"}><Icon name={conn === "done" ? "check" : "chart"} size={28} /></span>
    </div>
    <div class="pipecap"><span>{t("ob.pic.from." + via)}</span><span></span><span>{t("ob.pic.encrypted")}</span><span></span><span>{t("ob.pic.device")}</span></div>
    {#if conn === "done"}
      {#each accounts as a, k (a.id)}
        <div class="acct" style:animation-delay="{k * 140}ms"><span class="pi"><Icon name={a.balance < 0 ? "card" : "bank"} /></span><b>{a.name}</b><b class="num" use:countUp={{ value: a.balance ?? 0, format: cents }}></b></div>
      {/each}
    {:else}
      <p class="cap">{conn === "busy" ? t("ob.pic.pulling") : conn === "error" ? t("ob.pic.nothingSaved") : t("ob.pic.readOnly")}</p>
    {/if}
  {:else if step === "split"}
    {#if takeHome}<p class="cap">{t("ob.pic.takeHomeIs")} <b class="num" use:countUp={{ value: takeHome, format: whole }}></b></p>{/if}
    <div class="splitbar">
      {#each parts as p (p.k)}<div style:flex-grow={Math.max(p.v, 0.001)} style:background={p.c}>{p.v >= 12 ? p.v + "%" : ""}</div>{/each}
    </div>
    <div class="cards">
      {#each parts as p (p.k)}
        <div class="pv row3"><i class="sw" style:background={p.c}></i><span><b>{t("ob." + p.k)}</b><small>{t("ob.pic.what." + p.k)}</small></span>
          {#if takeHome}<b class="num" use:countUp={{ value: Math.round((takeHome * p.v) / 100), format: whole }}></b>{:else}<b>{p.v}%</b>{/if}</div>
      {/each}
    </div>
  {:else if step === "goal"}
    <div class="ring">
      <svg viewBox="0 0 100 100"><circle cx="50" cy="50" r="42" fill="none" stroke="var(--track)" stroke-width="9" />
        <circle class="arc" cx="50" cy="50" r="42" fill="none" stroke="var(--series-3)" stroke-width="9" stroke-linecap="round" pathLength="100" stroke-dasharray="100" stroke-dashoffset={shown && months ? 100 - Math.min(100, (12 / months) * 100) : 100} /></svg>
      <div class="mid">
        {#if goal === "none"}<b class="faint">{t("ob.pic.noGoal")}</b>
        {:else if months}<b>{t("ob.pic.months", { n: months })}</b><small class="faint">{t("ob.pic.to", { amount: whole(targetMinor) })}</small>
        {:else}<b>{whole(targetMinor)}</b>{/if}
      </div>
    </div>
    <p class="cap">{goal === "none" ? t("ob.pic.goalsLater") : months ? t("ob.pic.goalWhen", { amount: whole(saveMonthly), when }) : t("ob.pic.goalNoIncome")}</p>
  {:else}
    <span class="donewrap" bind:this={mark}>
      <svg class="done" width="140" height="140" viewBox="0 0 100 100"><circle cx="50" cy="50" r="44" fill="color-mix(in srgb, var(--good) 14%, transparent)" /><path d="M30 52 44 66 71 36" pathLength="1" fill="none" stroke="var(--good)" stroke-width="7" stroke-linecap="round" stroke-linejoin="round" /></svg>
    </span>
    <div class="summary">{#each summary as s, k (s)}<span style:animation-delay="{400 + k * 90}ms"><Icon name="check" size={14} />{s}</span>{/each}</div>
  {/if}
</div>

<style>
  .vis { width: min(520px, 100%); display: grid; gap: 12px; }
  .cap { text-align: center; color: var(--text-2); margin: 0; }
  .faint { color: var(--text-3); }
  .num { font-variant-numeric: tabular-nums; white-space: nowrap; }
  .hero { position: relative; }
  .hero svg { width: 100%; height: auto; display: block; filter: drop-shadow(0 20px 40px rgba(20, 40, 80, 0.12)); }
  .grow { transform-box: fill-box; transform-origin: bottom; animation: growY 800ms var(--ease-spring) both; }
  .wave { animation: wave 6s linear infinite; }
  .wave.slow { animation-duration: 9s; opacity: 0.55; }
  .float { position: absolute; display: flex; align-items: center; gap: 8px; padding: 9px 12px; border-radius: 12px; background: var(--card); box-shadow: var(--lift); font-size: 12.5px; white-space: nowrap; animation: floaty 6s ease-in-out infinite, rise var(--t-slow) var(--ease-out) both; }
  .float i { width: 8px; height: 8px; border-radius: 50%; }
  .scan { position: relative; width: 168px; height: 168px; border-radius: 40px; display: grid; place-items: center; background: var(--card); box-shadow: var(--lift); color: var(--accent); margin: 0 auto; overflow: hidden; }
  .scan::after { content: ""; position: absolute; left: 14px; right: 14px; height: 2px; background: var(--accent); box-shadow: 0 0 14px var(--accent); top: 20%; opacity: 0; }
  .scan.busy::after { opacity: 1; animation: scanline 1.1s ease-in-out infinite alternate; }
  .scan.ok { color: var(--good); }
  .draw { stroke-dasharray: 1; stroke-dashoffset: 1; animation: draw 600ms var(--ease-out) forwards; }
  .cards { display: grid; gap: 10px; }
  .pv { display: grid; grid-template-columns: 38px 1fr; gap: 12px; align-items: center; padding: 14px; border-radius: 14px; background: var(--card); box-shadow: var(--lift); transition: opacity var(--t-base), transform var(--t-base) var(--ease-out); animation: rise var(--t-slow) var(--ease-out) both; }
  .pv:nth-child(2) { animation-delay: 80ms; }
  .pv:nth-child(3) { animation-delay: 160ms; }
  .pv.off { opacity: 0.5; transform: scale(0.98); }
  .pv > span:last-child { display: grid; gap: 1px; }
  .pv b { font-size: 17px; }
  .pv small { color: var(--text-2); font-size: 12.5px; }
  .pv .inl { display: inline; }
  .pv.row3 { grid-template-columns: 12px 1fr auto; padding: 12px 14px; }
  .pv.row3 > span { display: grid; gap: 1px; }
  .sw { width: 12px; height: 12px; border-radius: 4px; }
  .pi { display: grid; place-items: center; width: 38px; height: 38px; border-radius: 10px; background: var(--accent-soft); color: var(--accent); }
  .meter { position: relative; display: block; height: 8px; border-radius: 4px; background: var(--track); margin-top: 6px; }
  .meter i { position: absolute; inset: 0 auto 0 0; border-radius: 4px; transition: width var(--t-slow) var(--ease-out); }
  .meter u { position: absolute; top: -3px; bottom: -3px; width: 2px; background: var(--text-2); transition: left var(--t-slow) var(--ease-out); }
  .pipe, .pipecap { display: grid; grid-template-columns: 64px 1fr 64px 1fr 64px; align-items: center; gap: 6px; }
  .pipecap { font-size: 11.5px; color: var(--text-2); text-align: center; }
  .node { display: grid; place-items: center; width: 64px; height: 64px; border-radius: 18px; background: var(--card); box-shadow: var(--lift); color: var(--accent); }
  .node.ok { color: var(--good); }
  .lane { position: relative; height: 2px; background: var(--line-strong); overflow: hidden; }
  .lane i { position: absolute; top: -2px; left: -20px; width: 18px; height: 6px; border-radius: 3px; background: var(--accent); }
  .busy .lane i { animation: travel 1.1s linear infinite; }
  .busy .lane i:nth-child(2) { animation-delay: 0.37s; }
  .busy .lane i:nth-child(3) { animation-delay: 0.74s; }
  .acct { display: grid; grid-template-columns: 36px 1fr auto; gap: 12px; align-items: center; padding: 12px 14px; border-radius: 12px; background: var(--card); box-shadow: var(--lift); animation: dropIn var(--t-slow) var(--ease-spring) both; }
  .acct .pi { width: 36px; height: 36px; background: color-mix(in srgb, var(--good) 14%, transparent); color: var(--good); }
  .splitbar { display: flex; height: 54px; border-radius: 12px; overflow: hidden; gap: 3px; }
  .splitbar > div { flex: 1 1 0; display: grid; place-items: center; color: #fff; font-weight: 650; font-size: 13px; overflow: hidden; white-space: nowrap; transition: flex-grow var(--t-slow) var(--ease-out); }
  .ring { position: relative; width: 200px; height: 200px; margin: 0 auto; }
  .ring svg { width: 100%; height: 100%; transform: rotate(-90deg); }
  .arc { transition: stroke-dashoffset 900ms var(--ease-out); }
  .mid { position: absolute; inset: 0; display: grid; place-content: center; text-align: center; }
  .mid b { font-size: 24px; }
  .donewrap { display: block; width: 140px; margin: 0 auto; }
  .done path { stroke-dasharray: 1; stroke-dashoffset: 1; animation: draw 520ms var(--ease-out) 200ms forwards; }
  .done circle { transform-origin: center; animation: pop 500ms var(--ease-spring) both; }
  .summary { display: flex; flex-wrap: wrap; gap: 8px; justify-content: center; }
  .summary span { display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px; border-radius: 99px; background: var(--card); box-shadow: var(--shadow); font-size: 13px; animation: rise var(--t-slow) var(--ease-out) both; }
  .summary :global(svg) { color: var(--good); }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .vis { width: min(340px, 100%); transform: scale(0.8); transform-origin: center; }
  :global(html:is([data-layout="phone"], [data-w="compact"])) .cards > :nth-child(n + 3) { display: none; }
  @media (prefers-reduced-motion: reduce) { .draw, .done path { stroke-dashoffset: 0; } }
  @keyframes wave { to { transform: translateX(-200px); } }
  @keyframes floaty { 50% { translate: 0 -8px; } }
  @keyframes scanline { from { top: 18%; } to { top: 80%; } }
  @keyframes travel { to { left: 100%; } }
  @keyframes dropIn { from { opacity: 0; transform: translateY(-14px) scale(0.97); } }
  @keyframes growY { from { transform: scaleY(0); } }
</style>
