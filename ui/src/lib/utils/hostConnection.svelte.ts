import type { StylusDataPoint } from "./data";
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

  sendStylusData(data: StylusDataPoint) {
    this.connectSocket();
    this.socketConnection.send(JSON.stringify(data))
  }

}

export const hostConnection = new HostConnection();
