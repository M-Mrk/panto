import type { HostMessage, InputArea, StylusDataPoint } from "./data";
import { WebSocketConnection } from "./websocket.svelte";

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

  sendInputArea(data: InputArea) {
    console.debug("Sending input_area");
    const msg: HostMessage = {
      kind: "input_area",
      data: data,
    }

    this.sendMessage(msg);
  }

}

export const hostConnection = new HostConnection();
