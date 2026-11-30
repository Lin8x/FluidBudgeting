<script lang="ts">
  // Original line icons, 20x20 grid, drawn with currentColor.
  let { name, size = 16 }: { name: string; size?: number } = $props();
  const P: Record<string, string> = {
    overview: "M3 10.5 10 4l7 6.5M5 9v7h4v-4h2v4h4V9",
    spending: "M10 3v14M6.5 6.5C6.5 5 8 4.5 10 4.5s3.5.8 3.5 2.3-1.6 2-3.5 2.4-3.5 1-3.5 2.6S8 14.5 10 14.5s3.5-.6 3.5-2.2",
    transactions: "M4 6h12M4 10h12M4 14h8",
    budgets: "M10 3a7 7 0 1 0 7 7h-7z M12 2.5V8h5.5A5.5 5.5 0 0 0 12 2.5z",
    accounts: "M3 8 10 4l7 4M4.5 8.5v6M8 8.5v6M12 8.5v6M15.5 8.5v6M3 16h14",
    investments: "M3 15l4.5-5 3 3L17 6M12.5 6H17v4.5",
    forecast: "M3 16c3-1 4-4 7-6s5-3 7-6M3 16h14M3 4v12",
    apps: "M4 4h4v4H4zM12 4h4v4h-4zM4 12h4v4H4zM12 12h4v4h-4z",
    settings: "M10 7.2a2.8 2.8 0 1 0 0 5.6 2.8 2.8 0 0 0 0-5.6zM10 2.5v2M10 15.5v2M2.5 10h2M15.5 10h2M4.7 4.7l1.4 1.4M13.9 13.9l1.4 1.4M4.7 15.3l1.4-1.4M13.9 6.1l1.4-1.4",
    lock: "M6 9V6.5a4 4 0 0 1 8 0V9M4.5 9h11v8h-11z",
    unlock: "M6 9V6.5a4 4 0 0 1 7.7-1.5M4.5 9h11v8h-11z",
    eye: "M2 10s3-5.5 8-5.5S18 10 18 10s-3 5.5-8 5.5S2 10 2 10zm8-2.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z",
    eyeoff: "M3 3l14 14M8.2 4.8A8 8 0 0 1 10 4.5c5 0 8 5.5 8 5.5a14 14 0 0 1-2.3 2.9M5.1 6.3A13.5 13.5 0 0 0 2 10s3 5.5 8 5.5c1.3 0 2.5-.4 3.5-.9",
    sync: "M15.5 7.5A6 6 0 0 0 4.6 7M4.5 12.5A6 6 0 0 0 15.4 13M15.5 3.5v4h-4M4.5 16.5v-4h4",
    plus: "M10 4v12M4 10h12",
    search: "M8.5 3.5a5 5 0 1 0 0 10 5 5 0 0 0 0-10zM12.2 12.2 16.5 16.5",
    sidebar: "M3 4.5h14v11H3zM8 4.5v11",
    chevron: "M7.5 4.5 13 10l-5.5 5.5",
    back: "M12.5 4.5 7 10l5.5 5.5",
    open: "M11 4h5v5M16 4l-7 7M14 11.5V16H4V6h4.5",
    import: "M10 3v9M6.5 8.5 10 12l3.5-3.5M4 14v2.5h12V14",
    export: "M10 12V3M6.5 6.5 10 3l3.5 3.5M4 14v2.5h12V14",
    trash: "M4 6h12M8 6V4h4v2M5.5 6l.8 10.5h7.4L14.5 6",
    edit: "M12.5 4.5l3 3L8 15H5v-3z",
    shield: "M10 2.5 16 5v5c0 4-3 6.5-6 7.5-3-1-6-3.5-6-7.5V5z",
    bank: "M3 8 10 4l7 4M4.5 8.5v6M8 8.5v6M12 8.5v6M15.5 8.5v6M3 16h14",
    check: "M4.5 10.5 8 14l7.5-8",
    warn: "M10 3 17.5 16h-15zM10 8v3.5M10 13.8v.2",
    info: "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 9v4.5M10 6.5v.2",
    close: "M5 5l10 10M15 5 5 15",
    fingerprint: "M6 15.5c.8-1.6 1-3.3 1-5.5a3 3 0 0 1 6 0c0 2 0 4.2-.8 6M4.3 12.5c.4-1 .7-2 .7-3.5a5 5 0 0 1 10 0c0 1.5 0 3-.3 4.5M10 10c0 2.6-.3 4.6-1.4 6.5",
    repeat: "M4 9V7.5A2.5 2.5 0 0 1 6.5 5H15l-2.5-2.5M16 11v1.5a2.5 2.5 0 0 1-2.5 2.5H5l2.5 2.5",
    calendar: "M4 5h12v11H4zM4 8.5h12M7.5 3v3M12.5 3v3",
    sparkle: "M10 3l1.6 4.4L16 9l-4.4 1.6L10 15l-1.6-4.4L4 9l4.4-1.6z",
    download: "M10 3v10M6 9l4 4 4-4M4 16.5h12",
    cloud: "M6 15.5a3.5 3.5 0 0 1-.4-7A4.5 4.5 0 0 1 14.3 7 3.3 3.3 0 0 1 14 15.5z",
    key: "M7.5 9.5a3.5 3.5 0 1 1 2.6 3.4L8.5 14.5H7v1.5H5.5v1.5H3v-2.5l4.5-4.5",
    mask: "M3 7c2-1.5 4.5-2 7-2s5 .5 7 2c0 4-2 7-4.5 7-1.2 0-1.8-1.5-2.5-1.5S8.7 14 7.5 14C5 14 3 11 3 7zM6 8.5h2.5M11.5 8.5H14",
  };
</script>

<svg width={size} height={size} viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={P[name] ?? P.info} />
</svg>
