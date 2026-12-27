<script lang="ts">
  import { onMount } from "svelte";
  import type { InputArea, StylusDataPoint } from "#lib/utils/data.ts";
  import { hostConnection } from "#lib/utils/hostConnection.svelte.ts";

  interface Props {
    onNewPoint?: (point: StylusDataPoint, buttons: number) => void;
    onListenerType?: (listenerType: string) => void;
  }

  let { onNewPoint, onListenerType }: Props = $props();

  let dataHistory: StylusDataPoint[] = $state([]);

  let drawingPoints: StylusDataPoint[] = [];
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
      tiltX: event.tiltX,
      tiltY: event.tiltY,
      timeStamp: performance.now(),
    };
    return point;
  }

  function handlePointerEvent(event: PointerEvent) {
    const stylusData = eventToStylusDataPoint(event);
    // getCoalescedEvents can gather events from outside the input area, so filter those
    if (
      stylusData.normalizedX > 1 ||
      stylusData.normalizedY > 1 ||
      stylusData.normalizedX < 0 ||
      stylusData.normalizedY < 0
    ) {
      return;
    }

    hostConnection.sendStylusData(stylusData);
    dataHistory.push(stylusData);

    const MAX_DRAW_POINTS = 250;
    drawingPoints.push(stylusData);
    if (drawingPoints.length > MAX_DRAW_POINTS) {
      drawingPoints.shift();
    }

    onNewPoint?.(stylusData, event.buttons);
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

    allEvents.forEach((event, _idx) => {
      handlePointerEvent(event);
    });
    if (!animationScheduled) {
      animationScheduled = true;

      window.requestAnimationFrame(() => {
        drawStylusDataPoints();
        animationScheduled = false;
      });
    }
  }

  function drawStylusDataPoints() {
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      return;
    }

    setCanvasSize();

    const size = getCanvasSize();
    const deNormaliseX = (x: number): number => {
      const width = size.pixelWidth;
      return width * x;
    };
    const deNormaliseY = (y: number): number => {
      const height = size.pixelHeight;
      return height * y;
    };

    if (drawingPoints.length < 2) {
      console.log("Too few points!");
      drawBackgroundPattern();
      return;
    }

    const getColor = (idxPoint: number) => {
      const step = idxPoint / (drawingPoints.length - 1);
      return `hsla(240, 100%, ${step * 100}%, ${step * 100}%)`;
    };

    const firstPoint = drawingPoints[0];

    ctx.strokeStyle = getColor(0);
    ctx.beginPath();
    ctx.moveTo(
      deNormaliseX(firstPoint.normalizedX),
      deNormaliseY(firstPoint.normalizedY),
    );

    for (let i = 1; i < drawingPoints.length; i++) {
      let point = drawingPoints[i];
      const x = deNormaliseX(point.normalizedX);
      const y = deNormaliseY(point.normalizedY);

      ctx.strokeStyle = getColor(i);
      ctx.lineTo(x, y);
      ctx.stroke();
      ctx.beginPath();
      ctx.moveTo(x, y);
    }

    drawBackgroundPattern();
  }

  function setCanvasSize() {
    const rect = canvas.getBoundingClientRect();

    canvas.width = rect.width;
    canvas.height = rect.height;
  }

  function resetCanvas() {
    setCanvasSize();
    drawingPoints = [];
    drawBackgroundPattern();
  }

  function drawBackgroundPattern() {
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      return;
    }

    let size = getCanvasSize();

    const SPACING = 75;
    const SIZE = 2.5;

    ctx.fillStyle = "lightgray";
    for (let x = SPACING / 2; x < size.pixelWidth; x += SPACING) {
      for (let y = SPACING / 2; y < size.pixelHeight; y += SPACING) {
        ctx.fillRect(x, y, SIZE, SIZE);
      }
    }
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
      resetCanvas();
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
    const listenerType = supportsPointerRawUpdate
      ? "onpointerrawupdate"
      : "pointermove";
    onListenerType?.(listenerType);

    window.addEventListener(listenerType, trackPointerEvent);

    setTimeout(() => {
      hostConnection.sendInputArea(getCanvasSize());
    }, 25);

    drawBackgroundPattern();

    return () => window.removeEventListener(listenerType, trackPointerEvent);
  });
</script>

<canvas
  id="pointer-pad"
  class="pointer-pad"
  onpointerenter={trackPointerEvent}
  onpointermove={trackPointerEvent}
  role=""
></canvas>

<style>
  .pointer-pad {
    display: block;
    width: 100%;
    height: 100%;
    min-width: 0;
    min-height: 0;
    background-color: #525252;
    touch-action: none;
    user-select: none;
  }
</style>
