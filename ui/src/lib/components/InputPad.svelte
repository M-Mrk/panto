<script lang="ts">
  import { onMount } from "svelte";
  import type { InputArea, StylusDataPoint } from "#lib/utils/data.ts";

  interface Props {
    onNewPoint?: (point: StylusDataPoint, buttons: number) => void;
    onNewInputArea?: (area: InputArea) => void;
    onListenerType?: (listenerType: string) => void;
  }

  let { onNewPoint, onNewInputArea, onListenerType }: Props = $props();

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
    event.preventDefault();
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
    if (allEvents.length === 0) {
      allEvents = [event];
    }

    allEvents.forEach((event, _idx) => {
      handlePointerEvent(event);
    });
    if (!animationScheduled) {
      animationScheduled = true;

      window.requestAnimationFrame(() => {
        drawCanvas();
        animationScheduled = false;
      });
    }
  }

  function createDeNormaliseFn(
    size: number,
  ): (normalisedValue: number) => number {
    return (normalisedValue: number): number => {
      const s = size;
      return s * normalisedValue;
    };
  }

  function drawStylusDataPoints() {
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      return;
    }

    const size = getCanvasSize();
    const deNormaliseX = createDeNormaliseFn(size.pixelWidth);
    const deNormaliseY = createDeNormaliseFn(size.pixelHeight);

    if (drawingPoints.length < 2) {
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
    ctx.stroke();
  }

  function drawPressureHotspot() {
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      return;
    }

    if (drawingPoints.length <= 0) {
      return;
    }
    const newestPoint = drawingPoints[drawingPoints.length - 1];

    const size = getCanvasSize();
    const deNormaliseX = createDeNormaliseFn(size.pixelWidth);
    const deNormaliseY = createDeNormaliseFn(size.pixelHeight);

    const x = deNormaliseX(newestPoint.normalizedX);
    const y = deNormaliseY(newestPoint.normalizedY);
    const r = 25 * newestPoint.pressure;
    const gradient = ctx.createRadialGradient(x, y, 0, x, y, r);

    const l = `${(1 - newestPoint.pressure / 2) * 100}%`;
    const innerColor = `hsla(0, 100%, ${l}, 100%)`;
    const outerColor = `hsla(0, 100%, ${l}, 0%)`;

    gradient.addColorStop(1, outerColor);
    gradient.addColorStop(0, innerColor);

    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.fillStyle = gradient;
    ctx.fill();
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

  function drawCanvas() {
    setCanvasSize();
    drawBackgroundPattern();
    drawStylusDataPoints();
    drawPressureHotspot();
  }

  function setCanvasSize() {
    const rect = canvas.getBoundingClientRect();

    canvas.width = rect.width;
    canvas.height = rect.height;
  }

  function resetCanvas() {
    setCanvasSize();
    drawCanvas();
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
      onNewInputArea?.(getCanvasSize());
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

    drawBackgroundPattern();
    return () => window.removeEventListener(listenerType, trackPointerEvent);
  });
</script>

<canvas
  id="pointer-pad"
  class="pointer-pad"
  onpointerenter={trackPointerEvent}
  onpointermove={trackPointerEvent}
  onpointerdown={trackPointerEvent}
  onpointerup={trackPointerEvent}
  onload={(_) => {
    onNewInputArea?.(getCanvasSize());
  }}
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
