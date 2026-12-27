import type { ButtonEvent, HostMessage, InputArea, StylusDataPoint } from "./data";
import { WebSocketConnection } from "./websocket.svelte";

function debounce<T extends (...args: any[]) => void>(funct: T, wait = 400) {
  let timeout: number;

  return (...args: Parameters<T>) => {
    clearTimeout(timeout);

    timeout = setTimeout(() => {
      funct(...args);
    }, wait);
  }
}

class HostConnection {
  private socketConnection = new WebSocketConnection();

  private connectSocket() {
    if (this.socketConnection.connected) {
      return;
    }

    const protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
    const url = `${protocol}//${window.location.host}/api/stylus`;
    this.socketConnection.connect(url);
  }

  private messageQueue: HostMessage[] = [];
  private sendMessage(msg: HostMessage) {
    this.messageQueue.push(msg);

    this.connectSocket();
    if (!this.socketConnection.connected) {
      return;
    }

    this.messageQueue.forEach(m => {
      this.socketConnection.send(JSON.stringify(m));
    });
    this.messageQueue = [];
  }

  sendStylusData(data: StylusDataPoint) {
    const msg: HostMessage = {
      kind: "stylus_point",
      data: data,
    };
    this.sendMessage(msg);
  }

  private sendInputAreaDebounced = debounce((data: InputArea) => {
    console.debug("Sending input_area");
    const msg: HostMessage = {
      kind: "input_area",
      data: data,
    }
    this.sendMessage(msg);
  })
  sendInputArea(data: InputArea) {
    console.debug("called sendInputArea");
    this.sendInputAreaDebounced(data);
  }

  sendButtonEvent(data: ButtonEvent) {
    const msg: HostMessage = {
      kind: "button",
      data: data,
    }
    this.sendMessage(msg);
  }
}

export const hostConnection = new HostConnection();
