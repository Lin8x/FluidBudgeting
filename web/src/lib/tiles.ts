// One color per section, the same on every platform (iOS: Sources/Views/Tiles.swift).
import type { Section } from "./state.svelte";
export type TileColor = "blue" | "green" | "teal" | "orange" | "red" | "purple" | "pink" | "indigo" | "gray" | "graphite";
export const SECTION_COLOR: Record<Section, TileColor> = { home: "blue", activity: "orange", plan: "red", wealth: "teal", insights: "purple", settings: "gray" };
export const AVATARS = ["bear", "cat", "bunny", "frog", "panda", "mouse"] as const;
