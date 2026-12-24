<script lang="ts">
  import { fly } from "svelte/transition";
  import type { StylusDataPoint } from "#lib/utils/data.ts";

  interface Props {
    points: StylusDataPoint[];
    listenerType: string;
    shown: boolean;
  }

  let { points, listenerType, shown }: Props = $props();

  let lastDataPoint: null | StylusDataPoint = $derived.by(() => {
    if (points.length === 0) {
      return null;
    } else {
      return points[points.length - 1];
    }
  });

  function calculateIntervalMs(): String {
    if (points.length < 100) {
      return "?";
    }

    const totalPoints = points.length;
    const firstPointInWindow = points[totalPoints - 100];
    const lastPointInWindow = points[totalPoints - 1];

    const timeDelta =
      lastPointInWindow.timeStamp - firstPointInWindow.timeStamp;

    return (timeDelta / 100).toFixed(2);
  }
</script>

{#if shown}
  <div
    class="diagnostics"
    transition:fly={{ x: "25%", duration: 75, opacity: 0 }}
  >
    {#if lastDataPoint === null}
      None
    {:else}
      <ul>type: {lastDataPoint.pointerType}</ul>
      <ul>x: {lastDataPoint.normalizedX}</ul>
      <ul>y: {lastDataPoint.normalizedY}</ul>
      <ul>pressure: {lastDataPoint.pressure}</ul>
      <ul>tiltX: {lastDataPoint.tiltX}</ul>
      <ul>tiltY: {lastDataPoint.tiltY}</ul>
      {#if points.length >= 100}
        <ul>interval: {calculateIntervalMs()}ms</ul>
      {/if}
    {/if}
    <ul>listener: {listenerType}</ul>
  </div>
{/if}

<style>
  .diagnostics {
    color: white;
    background-color: #292929;

    position: absolute;
    right: 0;
    top: 0;
    height: 100dvh;
    z-index: 5;
    padding-right: 15px;
  }
</style>
