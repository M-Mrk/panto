import { browser } from "$app/env";

export class WebSocketConnection {
  receiveQueue = $state<string[]>([]);
  connected = $state<boolean>(false);
  private socket: WebSocket | null = null;

  connect(url: string) {
    if (!browser || this.socket) {
      return;
    }

    this.socket = new WebSocket(url);

    this.socket.onopen = () => {
      console.debug("WebSocket is connected!");
      this.connected = true;
    }

    this.socket.onclose = () => {
      console.debug("WebSocket was closed!");
      this.connected = false;
    }

    this.socket.onerror = (err) => {
      console.error(`WebSocket encountered error: ${err}`);
    }

    this.socket.onmessage = (msg) => {
      console.debug(`WebSocket received message: ${msg.data}`)
      this.receiveQueue.push(msg.data);
    }
  }

  send(msg: string) {
    if (!this.connected) {
      return
    }
    this.socket?.send(msg);
  }

  disconnect() {
    this.socket?.close();
  }
}
