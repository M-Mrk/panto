<script lang="ts">
  import PointerPad from "#lib/components/PointerPad.svelte";
  import Diagnostics from "#lib/components/Diagnostics.svelte";
  import type { StylusDataPoint } from "#lib/utils/data.ts";

  let points = $state<StylusDataPoint[]>([]);
  let listenerType = $state("???");

  function handleNewStylusDataPoint(point: StylusDataPoint) {
    points.push(point);
    let size_delta = points.length - 1000;
    if (size_delta > 0) {
      for (let i = 0; i < size_delta; i++) {
        points.pop();
      }
    }
    console.log(points.length);
  }
</script>

<main>
  <div class="wrapper">
    <PointerPad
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
