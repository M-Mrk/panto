<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    onPress: () => void;
    children: Snippet;
  }

  let { onPress, children }: Props = $props();
</script>

<button onclick={onPress}>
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
</style>
