<script lang="ts">
  import InputPad from "#lib/components/InputPad.svelte";
  import Diagnostics from "#lib/components/Diagnostics.svelte";
  import type { StylusDataPoint } from "#lib/utils/data.ts";

  let points = $state<StylusDataPoint[]>([]);
  let listenerType = $state("???");

  function handleNewStylusDataPoint(point: StylusDataPoint) {
    points.push(point);
    if (points.length > 1000) {
      points.shift();
    }
    console.log(points.length);
  }
</script>

<main>
  <div class="wrapper">
    <InputPad
      onNewPoint={handleNewStylusDataPoint}
      onListenerType={(t) => (listenerType = t)}
    />
    <Diagnostics {points} {listenerType} />
  </div>
</main>

<style>
  .wrapper {
    display: grid;
    grid-template-columns: 0.75fr 0.25fr;
    grid-auto-rows: 1fr;
    width: 100dvw;
    height: 100dvh;
  }
</style>
