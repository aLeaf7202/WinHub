<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  interface AppStatus {
    version: string;
    db_path: string;
    db_ok: boolean;
    journal_mode: string;
  }

  let status = $state<AppStatus | null>(null);
  let errorMsg = $state<string | null>(null);

  onMount(async () => {
    try {
      status = await invoke<AppStatus>("get_app_status");
    } catch (err) {
      errorMsg = String(err);
    }
  });
</script>

<div class="space-y-6">
  <div class="rounded-xl border border-slate-800/80 bg-slate-900/60 p-6">
    <div class="flex flex-wrap items-center justify-between gap-4">
      <div>
        <span
          class="rounded-full border border-emerald-500/30 bg-emerald-500/10 px-2.5 py-0.5 text-xs font-medium text-emerald-300"
        >
          Phase 0 Baseline Ready
        </span>
        <h2 class="mt-2 text-xl font-semibold text-slate-100">Welcome to WinHub</h2>
        <p class="mt-1 text-sm text-slate-400">
          Your lightweight Windows 11 hub shell is running on Tauri v2 + Svelte + Rust + SQLite.
        </p>
      </div>
    </div>

    <div class="mt-5 grid gap-4 sm:grid-cols-3">
      <div class="rounded-lg border border-slate-800 bg-slate-950/60 p-4">
        <div class="text-xs font-medium text-slate-400">Backend Status</div>
        <div class="mt-1 text-sm font-semibold text-slate-100">
          {#if status}
            Connected (v{status.version})
          {:else if errorMsg}
            Error: {errorMsg}
          {:else}
            Checking...
          {/if}
        </div>
      </div>

      <div class="rounded-lg border border-slate-800 bg-slate-950/60 p-4">
        <div class="text-xs font-medium text-slate-400">Database Mode</div>
        <div class="mt-1 text-sm font-semibold text-slate-100">
          {status ? `SQLite · ${status.journal_mode.toUpperCase()}` : "Loading..."}
        </div>
      </div>

      <div class="rounded-lg border border-slate-800 bg-slate-950/60 p-4">
        <div class="text-xs font-medium text-slate-400">Storage Path</div>
        <div
          class="mt-1 truncate text-xs font-medium text-slate-300"
          title={status?.db_path ?? ""}
        >
          {status?.db_path ?? "Initializing..."}
        </div>
      </div>
    </div>
  </div>

  <div class="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
    <a
      href="/apps"
      class="rounded-xl border border-slate-800/80 bg-slate-900/40 p-5 transition hover:border-sky-500/40 hover:bg-slate-900/70"
    >
      <div class="text-xs font-medium text-sky-400">Phase 2</div>
      <div class="mt-1 text-base font-semibold text-slate-100">App List & Usage</div>
      <p class="mt-1 text-xs text-slate-400">
        Foreground app tracking, installed inventory, and live per-app stats.
      </p>
    </a>

    <a
      href="/monitor"
      class="rounded-xl border border-slate-800/80 bg-slate-900/40 p-5 transition hover:border-sky-500/40 hover:bg-slate-900/70"
    >
      <div class="text-xs font-medium text-sky-400">Phase 3</div>
      <div class="mt-1 text-base font-semibold text-slate-100">Resource Monitor</div>
      <p class="mt-1 text-xs text-slate-400">
        On-demand real-time CPU, RAM, storage I/O, and top processes.
      </p>
    </a>

    <a
      href="/controls"
      class="rounded-xl border border-slate-800/80 bg-slate-900/40 p-5 transition hover:border-sky-500/40 hover:bg-slate-900/70"
    >
      <div class="text-xs font-medium text-sky-400">Phase 4</div>
      <div class="mt-1 text-base font-semibold text-slate-100">Device Controls</div>
      <p class="mt-1 text-xs text-slate-400">
        Volume, audio devices, Wi-Fi, Bluetooth, brightness, and power shortcuts.
      </p>
    </a>
  </div>
</div>
