<script lang="ts">
  import type { StylusDataPoint } from "#lib/utils/data.ts";

  interface Props {
    points: StylusDataPoint[];
    listenerType: string;
  }

  let { points, listenerType }: Props = $props();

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

<div class="diagnostics">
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

<style>
  .diagnostics {
    color: white;
    background-color: #292929;
  }
</style>
