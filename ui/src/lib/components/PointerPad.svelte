<script lang="ts">
  import { onMount } from "svelte";
  import { WebSocketConnection } from "#lib/utils/websocket.svelte.ts";

  let listenerType: string = $state("???");
  let lastData: null | DataPoint = $state(null);
  let dataHistory: DataPoint[] = $state([]);

  let drawQueue: DataPoint[] = [];
  let animationScheduled: boolean = false;
  let socketConnection: WebSocketConnection = new WebSocketConnection();

  let canvas: HTMLCanvasElement;

  interface DataPoint {
    pointerType: string;
    normalizedX: number;
    normalizedY: number;
    pressure: number;
    timeStamp: number;
  }

  function eventToDataPoint(event: PointerEvent): DataPoint {
    let canvasSize = canvas.getBoundingClientRect();
    let normalizedX = event.offsetX / canvasSize.width;
    let normalizedY = event.offsetY / canvasSize.height;

    const point: DataPoint = {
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
      lastData = eventToDataPoint(event);
      transmitDataPoint(lastData);
      dataHistory.push(lastData);
      drawQueue.push(lastData);
    });

    if (!animationScheduled) {
      animationScheduled = true;

      window.requestAnimationFrame(() => {
        drawQueue.forEach((point, _idx) => {
          drawDataPoint(point);
        });
        drawQueue = [];
        animationScheduled = false;
      });
    }
  }

  function drawDataPoint(dataPoint: DataPoint) {
    let ctx = canvas.getContext("2d");

    if (ctx === null) {
      console.error("Failed to get ctx to canvas!");
      return;
    }

    const dotSize = 2;
    ctx.fillStyle = "blue";
    ctx.fillRect(
      dataPoint.normalizedX - dotSize,
      dataPoint.normalizedY - dotSize,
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

  function transmitDataPoint(point: DataPoint) {
    let msg = JSON.stringify(point);
    if (!socketConnection.connected) {
      const protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
      const url = `${protocol}//${window.location.host}/api/stylus`;
      socketConnection.connect(url);
    }

    socketConnection.send(msg);
  }

  $effect(() => {
    const canvas = document.getElementById("pointer-pad") as HTMLCanvasElement;

    let canvasResizeObserver: ResizeObserver;

    canvasResizeObserver = new ResizeObserver(() => {
      setCanvasSize();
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
    {#if lastData === null}
      None
    {:else}
      <ul>type: {lastData.pointerType}</ul>
      <ul>x: {lastData.normalizedX}</ul>
      <ul>y: {lastData.normalizedY}</ul>
      <ul>pressure: {lastData.pressure}</ul>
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
