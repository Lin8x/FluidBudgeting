<script lang="ts">
  // Pictures for empty states, in the app icon's style (design/icons/empty). Decorative only.
  let { kind = "receipt" }: { kind?: "receipt" | "chart" | "target" | "cards" | "coins" } = $props();
  const FILE = { receipt: "receipt", chart: "chart", target: "goals", cards: "budgets", coins: "accounts" };
</script>

<img class="art" src="./art/empty/{FILE[kind]}.svg" alt="" width="120" height="120" />

<style>
  .art { display: block; margin: 0 auto 6px; animation: rise var(--t-slow) var(--ease-out) both; }
</style>
