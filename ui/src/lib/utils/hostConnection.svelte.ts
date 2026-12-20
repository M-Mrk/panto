import type { StylusDataPoint } from "./data";
import { WebSocketConnection } from "./websocket.svelte";

type HostMessage =
  | {
    kind: "stylus_point";
    data: StylusDataPoint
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

  private sendMessage(msg: HostMessage) {
    this.connectSocket();
    this.socketConnection.send(JSON.stringify(msg));
  }

  sendStylusData(data: StylusDataPoint) {
    const msg: HostMessage = {
      kind: "stylus_point",
      data: data,
    };

    this.sendMessage(msg);
  }

}

export const hostConnection = new HostConnection();
