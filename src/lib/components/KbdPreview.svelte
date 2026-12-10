<script lang="ts">
  import { studio } from '../state.svelte';

  let lines = $derived(studio.kbd.split('\n'));
  let errorLine = $derived(studio.problem?.line ?? null);
</script>

<section class="overflow-auto rounded-xl border border-border bg-panel font-mono text-xs leading-5 select-text">
  <table class="w-full border-collapse">
    <tbody>
      {#each lines as line, i (i)}
        <tr class={errorLine === i + 1 ? 'bg-err/15' : ''}>
          <td class="w-10 pr-3 text-right align-top text-muted select-none">{i + 1}</td>
          <td class="pr-4 whitespace-pre">{line}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  {#if studio.problem?.help}
    <p class="border-t border-border p-2 font-sans text-muted">{studio.problem.help}</p>
  {/if}
</section>
