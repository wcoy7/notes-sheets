/**
 * Omabinder Live Share blind relay for Cloudflare Workers + Durable Objects.
 *
 * - Compatible with Cloudflare's Workers Free plan (SQLite-backed Durable Objects
 *   + WebSocket Hibernation API: 100k req/day, 20:1 incoming WS ratio, 0 idle GB-s).
 * - Never stores or decrypts document contents: clients exchange E2E-encrypted
 *   `OMABINDER-ENC-V1:...` frames using a shared room key in the invite URL fragment.
 * - Includes frame prefix validation, max peer cap, and per-socket rate limiting.
 */

export interface Env {
  ROOMS: DurableObjectNamespace;
}

const MAX_FRAME_BYTES = 64 * 1024;
const MAX_PEERS_PER_ROOM = 64;
const ENVELOPE_PREFIX = "OMABINDER-ENC-V1:";
const MAX_MSGS_PER_SECOND = 30;

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);
    const match = url.pathname.match(/^\/room\/([A-Za-z0-9_-]{3,64})$/);
    if (!match) {
      return new Response("Omabinder Live Relay. Connect via WebSocket at /room/<room-id>.", {
        status: 200,
        headers: { "content-type": "text/plain; charset=utf-8" },
      });
    }
    if (request.headers.get("Upgrade") !== "websocket") {
      return new Response("Expected WebSocket upgrade.", { status: 426 });
    }
    const id = env.ROOMS.idFromName(match[1]);
    return env.ROOMS.get(id).fetch(request);
  },
};

export class CollabRoom implements DurableObject {
  private readonly rates = new WeakMap<WebSocket, { windowStart: number; count: number }>();

  constructor(private readonly ctx: DurableObjectState) {}

  async fetch(request: Request): Promise<Response> {
    if (request.headers.get("Upgrade") !== "websocket") {
      return new Response("Expected WebSocket upgrade.", { status: 426 });
    }
    if (this.ctx.getWebSockets().length >= MAX_PEERS_PER_ROOM) {
      return new Response("Room is full.", { status: 429 });
    }
    const pair = new WebSocketPair();
    const [client, server] = Object.values(pair);
    this.ctx.acceptWebSocket(server);
    return new Response(null, { status: 101, webSocket: client });
  }

  async webSocketMessage(ws: WebSocket, message: string | ArrayBuffer): Promise<void> {
    if (typeof message !== "string") {
      ws.close(1003, "Only text encrypted envelopes are accepted.");
      return;
    }
    if (message.length > MAX_FRAME_BYTES) {
      ws.close(1009, "Frame exceeds 64 KiB limit.");
      return;
    }
    if (!message.startsWith(ENVELOPE_PREFIX)) {
      ws.close(1008, "Rejected non-encrypted frame.");
      return;
    }

    const now = Date.now();
    const state = this.rates.get(ws) ?? { windowStart: now, count: 0 };
    if (now - state.windowStart >= 1000) {
      state.windowStart = now;
      state.count = 0;
    }
    state.count += 1;
    this.rates.set(ws, state);
    if (state.count > MAX_MSGS_PER_SECOND) {
      ws.close(1008, "Rate limit exceeded.");
      return;
    }

    for (const peer of this.ctx.getWebSockets()) {
      if (peer !== ws) {
        try {
          peer.send(message);
        } catch {
          // Stale peer socket will close on its own.
        }
      }
    }
  }

  async webSocketClose(ws: WebSocket, code: number, reason: string): Promise<void> {
    ws.close(code, reason);
  }
}
