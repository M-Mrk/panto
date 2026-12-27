<script lang="ts">
  import { fly } from "svelte/transition";
  import type { StylusDataPoint } from "#lib/utils/data.ts";

  interface Props {
    points: StylusDataPoint[];
    listenerType: string;
    buttons: number;
    shown: boolean;
  }

  let { points, listenerType, buttons, shown }: Props = $props();

  let lastDataPoint: null | StylusDataPoint = $derived.by(() => {
    if (points.length === 0) {
      return null;
    } else {
      return points[points.length - 1];
    }
  });

  function calculateHz(): string {
    if (points.length < 100) {
      return "?";
    }

    const totalPoints = points.length;
    const firstPointInWindow = points[totalPoints - 100];
    const lastPointInWindow = points[totalPoints - 1];

    const timeDelta =
      lastPointInWindow.timeStamp - firstPointInWindow.timeStamp;

    return (100 / (timeDelta / 1000)).toPrecision(3);
  }

  function bitOn(idx: number): boolean {
    return (buttons & idx) === idx;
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
      <table>
        <tbody>
          <tr>
            <td>type</td>
            <td>{lastDataPoint.pointerType}</td>
          </tr>
          <tr>
            <td>x</td>
            <td>{lastDataPoint.normalizedX.toPrecision(3)}</td>
          </tr>
          <tr>
            <td>y</td>
            <td>{lastDataPoint.normalizedY.toPrecision(3)}</td>
          </tr>
          <tr>
            <td>pressure</td>
            <td>{lastDataPoint.pressure.toPrecision(3)}</td>
          </tr>
          <tr>
            <td>tiltX</td>
            <td>{lastDataPoint.tiltX}</td>
          </tr>
          <tr>
            <td>tiltY</td>
            <td>{lastDataPoint.tiltY}</td>
          </tr>
          <tr>
            <td>buttons</td>
            <td>
              <box class={{ pressed: bitOn(1) }}>1</box>
              <box class={{ pressed: bitOn(2) }}>2</box>
              <box class={{ pressed: bitOn(4) }}>4</box>
              <box class={{ pressed: bitOn(8) }}>8</box>
              <box class={{ pressed: bitOn(16) }}>16</box>
              <box class={{ pressed: bitOn(32) }}>32</box>
            </td>
          </tr>
          <tr>
            <td>listener</td>
            <td>{listenerType}</td>
          </tr>

          {#if points.length >= 100}
            <tr>
              <td>hz</td>
              <td>{calculateHz()}Hz</td>
            </tr>
          {/if}
        </tbody>
      </table>
    {/if}
  </div>
{/if}

<style>
  .diagnostics {
    color: white;
    background-color: #292929;

    position: absolute;
    right: 0;
    top: 0;
    bottom: 0;
    z-index: 5;
    padding: 10px;
  }

  table {
    border-collapse: separate;
    border-spacing: 20px 0;
  }

  td:last-child {
    text-align: right;
  }

  box {
    padding: 0 2px 0 2px;
    aspect-ratio: 1 / 1;
  }

  .pressed {
    background-color: white;
    color: black;
  }
</style>
