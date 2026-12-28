<script lang="ts">
  import InputPad from "#lib/components/InputPad.svelte";
  import Diagnostics from "#lib/components/Diagnostics.svelte";
  import Button from "#lib/elements/Button.svelte";
  import ButtonBar from "#lib/components/buttonBar.svelte";

  import {
    MonitorActivityIcon,
    MaximizeIcon,
    MinimizeIcon,
  } from "@lucide/svelte";

  import type { ButtonEvent, StylusDataPoint } from "#lib/utils/data.ts";
  import { ButtonManager } from "#lib/utils/buttonManager.svelte.ts";
  import { hostConnection } from "#lib/utils/hostConnection.svelte.ts";
  import { browser } from "$app/env";
  import { onMount } from "svelte";

  let buttonManager = $state(new ButtonManager(handleNewButtonEvents));

  let points = $state<StylusDataPoint[]>([]);
  let buttons = $state<number[]>([]);
  let listenerType = $state("???");

  let diagnosticsShown = $state(false);
  let isFullscreen = $state(false);

  onMount(() => {
    document.addEventListener("fullscreenchange", () => {
      isFullscreen = document.fullscreenElement != null;
    });
  });

  function handleNewStylusDataPoint(point: StylusDataPoint, btns: number) {
    points.push(point);
    if (points.length > 1000) {
      points.shift();
    }
    hostConnection.sendStylusData(point);

    buttons.push(btns);
    if (buttons.length > 1000) {
      buttons.shift();
    }
    buttonManager.updateFromMask(btns);
  }

  function handleNewButtonEvents(events: ButtonEvent[]) {
    events.forEach((event) => {
      hostConnection.sendButtonEvent(event);
    });
  }

  async function toggleFullscreen() {
    try {
      if (!isFullscreen) {
        await document.documentElement.requestFullscreen();
      } else {
        await document.exitFullscreen();
      }
    } catch (err) {
      let message = "unexpected";
      if (err instanceof Error) {
        message = err.message;
      }
      console.error(`Failed to trigger full screen: ${message}`);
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

      <ButtonBar {buttonManager} />

      <Button onPress={toggleFullscreen}>
        {#if !isFullscreen}
          <MaximizeIcon />
        {:else}
          <MinimizeIcon />
        {/if}
      </Button>
    </div>

    <InputPad
      onNewPoint={handleNewStylusDataPoint}
      onNewInputArea={(area) => {
        hostConnection.sendInputArea(area);
      }}
      onListenerType={(t) => (listenerType = t)}
    />
  </div>

  <Diagnostics
    {points}
    {listenerType}
    buttons={buttons[buttons.length - 1]}
    shown={diagnosticsShown}
  />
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
    justify-content: space-between;
  }
</style>
