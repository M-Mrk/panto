<script lang="ts">
  import { ButtonManager } from "#lib/utils/buttonManager.svelte.ts";
  import Button from "#lib/elements/Button.svelte";
  import type { ButtonInteraction, ButtonKind } from "#lib/utils/data.ts";
  import type { Component } from "svelte";

  import { PenLine, Eraser } from "@lucide/svelte";
  import PenNumber1 from "#lib/extra-icons/PenNumber1.svelte";
  import PenNumber2 from "#lib/extra-icons/PenNumber2.svelte";
  import PenNumber3 from "#lib/extra-icons/PenNumber3.svelte";
  import PenNumber4 from "#lib/extra-icons/PenNumber4.svelte";

  interface Props {
    buttonManager: ButtonManager;
  }

  let { buttonManager }: Props = $props();

  function handleButtonInteraction(
    interaction: ButtonInteraction,
    kind: ButtonKind,
  ) {
    buttonManager.updateFromEvent({ interaction: interaction, kind: kind });
  }

  const buttons: [ButtonKind, Component][] = [
    ["primary", PenLine],
    ["secondary", PenNumber1],
    ["aux", PenNumber2],
    ["fourth", PenNumber3],
    ["fifth", PenNumber4],
    ["eraser", Eraser],
  ];
</script>

<div class="wrapper">
  {#each buttons as [kind, Icon]}
    <Button
      onDown={() => {
        handleButtonInteraction("down", kind);
      }}
      onUp={() => {
        handleButtonInteraction("up", kind);
      }}
      highlight={buttonManager.checkPressed(kind)}
    >
      <Icon />
    </Button>
  {/each}
</div>

<style>
  .wrapper {
    display: flex;
    flex-direction: row;
  }
</style>
