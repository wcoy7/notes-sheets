# Omabinder Live Share — Cloudflare Relay

Stateless, blind WebSocket relay for Omabinder **Live Share**, built for the **Cloudflare Workers Free plan** using **SQLite-backed Durable Objects** and the **WebSocket Hibernation API**.

## Free Tier Quotas

- **100,000 requests/day** (20 incoming WebSocket messages = 1 billed request → ~2M incoming messages/day)
- **Outgoing broadcasts are free**
- **0 GB-s duration while rooms are idle** (WebSocket Hibernation)
- **End-to-end encrypted:** Clients encrypt every frame with ChaCha20 + HMAC-SHA256 before sending. This relay never stores or sees plaintext.

## Deploy

```sh
npm install -g wrangler
wrangler login
cd relay/cloudflare
wrangler deploy
```

Connect clients to `wss://<your-worker>.workers.dev/room/<room-id>`.
