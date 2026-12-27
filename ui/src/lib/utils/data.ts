export interface StylusDataPoint {
  pointerType: string;
  normalizedX: number;
  normalizedY: number;
  pressure: number;
  tiltX: number;
  tiltY: number;
  timeStamp: number;
}

export interface InputArea {
  pixelWidth: number,
  pixelHeight: number,
}

export type ButtonKind =
  "primary" | "secondary" | "aux" | "fourth" | "fifth" | "eraser"

export type ButtonInteraction =
  "down" | "up"

export interface ButtonMessage {
  kind: ButtonKind,
  interaction: ButtonInteraction,
}

export type HostMessage =
  | {
    kind: "stylus_point";
    data: StylusDataPoint
  }
  | {
    kind: "input_area";
    data: InputArea
  }
  | {
    kind: "button";
    data: ButtonMessage
  }
