<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    onPress?: () => void;
    onDown?: () => void;
    onUp?: () => void;
    highlight?: boolean;
    children: Snippet;
  }

  let { onPress, onDown, onUp, highlight, children }: Props = $props();
</script>

<button
  onclick={onPress}
  onmousedown={onDown}
  onmouseup={onUp}
  class={{ highlight }}
>
  {@render children()}
</button>

<style>
  button {
    all: unset;
    cursor: pointer;
    background-color: gray;
    height: 100%;
    width: auto;
    aspect-ratio: 1/1;

    display: flex;
    align-items: center;
    justify-content: center;
  }

  button.highlight {
    background-color: goldenrod;
  }
</style>
