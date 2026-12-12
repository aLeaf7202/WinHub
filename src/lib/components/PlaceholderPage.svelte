<script lang="ts">
  interface Props {
    title: string;
    phase: string;
    description: string;
    highlights: string[];
  }

  let { title, phase, description, highlights }: Props = $props();
</script>

<div class="max-w-3xl space-y-6">
  <div class="rounded-xl border border-slate-800/80 bg-slate-900/60 p-6">
    <div class="mb-3 flex items-center gap-3">
      <span
        class="rounded-full border border-sky-500/30 bg-sky-500/10 px-2.5 py-0.5 text-xs font-medium text-sky-300"
      >
        {phase}
      </span>
      <h2 class="text-xl font-semibold text-slate-100">{title}</h2>
    </div>
    <p class="text-sm leading-relaxed text-slate-400">{description}</p>

    <div class="mt-5 border-t border-slate-800/80 pt-4">
      <h3 class="mb-2.5 text-xs font-semibold tracking-wider text-slate-400 uppercase">
        Planned Capabilities
      </h3>
      <ul class="grid gap-2 sm:grid-cols-2">
        {#each highlights as item}
          <li class="flex items-start gap-2 text-sm text-slate-300">
            <span class="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-sky-400"></span>
            <span>{item}</span>
          </li>
        {/each}
      </ul>
    </div>
  </div>
</div>
