<script lang="ts">
  let lastEvent: null | PointerEvent = $state(null);
  let lastData: null | DataPoint = $state(null);

  let dataHistory: DataPoint[] = $state([]);

  interface DataPoint {
    pointerType: string;
    offsetX: number;
    offsetY: number;
    pressure: number;
  }

  function eventToDataPoint(event: PointerEvent): DataPoint {
    const point: DataPoint = {
      pointerType: event.pointerType,
      offsetX: event.offsetX,
      offsetY: event.offsetY,
      pressure: event.pressure,
    };
    return point;
  }

  function trackPointerEvent(event: PointerEvent) {
    lastEvent = event;
    lastData = eventToDataPoint(event);
    dataHistory.push(lastData);
    drawDataPoint(lastData);
  }

  function drawDataPoint(dataPoint: DataPoint) {
    let canvas = document.getElementById("pointer-pad") as HTMLCanvasElement;
    let ctx = canvas.getContext("2d");

    if (ctx === null) {
      console.error("Failed to get ctx to canvas!");
      return;
    }

    const dotSize = 1;
    ctx.fillStyle = "blue";
    ctx.fillRect(
      dataPoint.offsetX - dotSize,
      dataPoint.offsetY - dotSize,
      dotSize,
      dotSize,
    );
  }

  let canvasResizeObserver: ResizeObserver;

  $effect(() => {
    const canvas = document.getElementById("pointer-pad") as HTMLCanvasElement;

    canvasResizeObserver = new ResizeObserver(() => {
      setCanvasSize();
    });

    canvasResizeObserver.observe(canvas);

    return () => canvasResizeObserver.disconnect();
  });

  function setCanvasSize() {
    const canvas = document.getElementById("pointer-pad") as HTMLCanvasElement;

    const rect = canvas.getBoundingClientRect();

    canvas.width = rect.width;
    canvas.height = rect.height;
  }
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
      <ul>x: {lastData.offsetX}</ul>
      <ul>y: {lastData.offsetY}</ul>
      <ul>pressure: {lastData.pressure}</ul>
    {/if}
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
