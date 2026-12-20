<script lang="ts">
  import { onMount } from "svelte";
  import type { InputArea, StylusDataPoint } from "#lib/utils/data.ts";
  import { hostConnection } from "#lib/utils/hostConnection.svelte.ts";

  let listenerType: string = $state("???");
  let lastStylusData: null | StylusDataPoint = $state(null);
  let dataHistory: StylusDataPoint[] = $state([]);

  let drawQueue: StylusDataPoint[] = [];
  let animationScheduled: boolean = false;

  let canvas: HTMLCanvasElement;

  function eventToStylusDataPoint(event: PointerEvent): StylusDataPoint {
    let canvasSize = canvas.getBoundingClientRect();
    let normalizedX = event.offsetX / canvasSize.width;
    let normalizedY = event.offsetY / canvasSize.height;

    const point: StylusDataPoint = {
      pointerType: event.pointerType,
      normalizedX: normalizedX,
      normalizedY: normalizedY,
      pressure: event.pressure,
      timeStamp: performance.now(),
    };
    return point;
  }

  function trackPointerEvent(ev: Event) {
    const event = ev as PointerEvent;

    if (!(event.target instanceof Node) || !canvas.contains(event.target)) {
      return;
    }

    let allEvents = [event];

    // getCoalescedEvents errors on Safari if not over https
    try {
      allEvents = event.getCoalescedEvents();
    } catch {}

    console.debug(allEvents.length);
    allEvents.forEach((event, _idx) => {
      const stylusData = eventToStylusDataPoint(event);
      if (
        stylusData.normalizedX > 1 ||
        stylusData.normalizedY > 1 ||
        stylusData.normalizedX < 0 ||
        stylusData.normalizedY < 0
        // TODO: figure out what causes this, probably incorrect pad size
      ) {
        return; // Skip incorrect data points
      }

      hostConnection.sendStylusData(stylusData);
      dataHistory.push(stylusData);
      drawQueue.push(stylusData);
      lastStylusData = stylusData;
    });

    if (!animationScheduled) {
      animationScheduled = true;

      window.requestAnimationFrame(() => {
        drawQueue.forEach((point, _idx) => {
          drawStylusDataPoint(point);
        });
        drawQueue = [];
        animationScheduled = false;
      });
    }
  }

  function drawStylusDataPoint(dataPoint: StylusDataPoint) {
    let ctx = canvas.getContext("2d");

    if (ctx === null) {
      console.error("Failed to get ctx to canvas!");
      return;
    }
    const canvasSize = getCanvasSize();

    const dotSize = 2;
    ctx.fillStyle = "blue";
    ctx.fillRect(
      dataPoint.normalizedX * canvasSize.pixelWidth - dotSize,
      dataPoint.normalizedY * canvasSize.pixelHeight - dotSize,
      dotSize,
      dotSize,
    );
  }

  function setCanvasSize() {
    const rect = canvas.getBoundingClientRect();

    canvas.width = rect.width;
    canvas.height = rect.height;
  }

  function calculateIntervalMs(): String {
    if (dataHistory.length < 100) {
      return "?";
    }

    const totalPoints = dataHistory.length;
    const firstPointInWindow = dataHistory[totalPoints - 100];
    const lastPointInWindow = dataHistory[totalPoints - 1];

    const timeDelta =
      lastPointInWindow.timeStamp - firstPointInWindow.timeStamp;

    return (timeDelta / 100).toFixed(2);
  }

  function clearCanvas() {
    setCanvasSize();
  }

  function getCanvasSize(): InputArea {
    const size = canvas.getBoundingClientRect();
    return {
      pixelWidth: size.width,
      pixelHeight: size.height,
    };
  }

  $effect(() => {
    const canvas = document.getElementById("pointer-pad") as HTMLCanvasElement;

    let canvasResizeObserver: ResizeObserver;

    canvasResizeObserver = new ResizeObserver(() => {
      setCanvasSize();
      hostConnection.sendInputArea(getCanvasSize());
    });

    canvasResizeObserver.observe(canvas);

    return () => canvasResizeObserver.disconnect();
  });

  onMount(() => {
    canvas = document.getElementById("pointer-pad") as HTMLCanvasElement;

    const supportsPointerRawUpdate = "onpointerrawupdate" in window;
    if (!supportsPointerRawUpdate) {
      console.warn("onpointerrawupdate is not supported!");
    }
    listenerType = supportsPointerRawUpdate
      ? "onpointerrawupdate"
      : "pointermove";

    window.addEventListener(listenerType, trackPointerEvent);

    setTimeout(() => {
      hostConnection.sendInputArea(getCanvasSize());
    }, 25);

    return () => window.removeEventListener(listenerType, trackPointerEvent);
  });
</script>

<div class="wrapper">
  <canvas
    id="pointer-pad"
    class="pointer-pad"
    onpointerenter={trackPointerEvent}
    onpointermove={trackPointerEvent}
    role=""
  ></canvas>
  <div class="diagnostics">
    {#if lastStylusData === null}
      None
    {:else}
      <ul>type: {lastStylusData.pointerType}</ul>
      <ul>x: {lastStylusData.normalizedX}</ul>
      <ul>y: {lastStylusData.normalizedY}</ul>
      <ul>pressure: {lastStylusData.pressure}</ul>
      {#if dataHistory.length >= 100}
        <ul>interval: {calculateIntervalMs()}ms</ul>
      {/if}
    {/if}
    <ul>listener: {listenerType}</ul>
    <button onclick={clearCanvas}>Clear</button>
  </div>
</div>

<style>
  .wrapper {
    display: grid;
    grid-template-columns: 0.75fr 0.25fr;
    grid-auto-rows: 1fr;
    width: 100dvw;
    height: 100dvh;
  }

  .pointer-pad {
    display: block;
    width: 100%;
    height: 100%;
    min-width: 0;
    min-height: 0;
    background-color: #525252;
    touch-action: none;
  }

  .diagnostics {
    color: white;
    background-color: #292929;
  }
</style>
