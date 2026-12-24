<script lang="ts">
  import InputPad from "#lib/components/InputPad.svelte";
  import Diagnostics from "#lib/components/Diagnostics.svelte";

  import Button from "#lib/elements/Button.svelte";
  import { MonitorActivityIcon } from "@lucide/svelte";

  import type { StylusDataPoint } from "#lib/utils/data.ts";

  let points = $state<StylusDataPoint[]>([]);
  let listenerType = $state("???");

  let diagnosticsShown = $state(false);
  function handleNewStylusDataPoint(point: StylusDataPoint) {
    points.push(point);
    if (points.length > 1000) {
      points.shift();
    }
  }
</script>

<main>
  <div class="wrapper">
    <div class="top-bar">
      <Button
        onPress={() => {
          diagnosticsShown = !diagnosticsShown;
        }}
      >
        <MonitorActivityIcon />
      </Button>
    </div>

    <InputPad
      onNewPoint={handleNewStylusDataPoint}
      onListenerType={(t) => (listenerType = t)}
    />
  </div>

  <Diagnostics {points} {listenerType} shown={diagnosticsShown} />
</main>

<style>
  main {
    width: 100%;
    height: 100%;
  }

  .wrapper {
    display: grid;
    grid-template-columns: 1fr;
    grid-auto-rows: 1fr 10fr;
    width: 100%;
    height: 100%;
  }

  .top-bar {
    display: flex;
    flex-direction: row;
    gap: 5px;
    background-color: lightgrey;
  }
</style>
