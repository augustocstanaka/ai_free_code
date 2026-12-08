# Spotify Desktop on WSL2 Ubuntu behind a Corporate HTTP Proxy

**Review, assessments, pitfalls, workarounds, research, certificates, proxy/network idiosyncrasies, audio routing — and the complete build notes to keep Spotify running.**

| | |
|---|---|
| **Document type** | Post-incident review + reproducible runbook + field notes |
| **Status** | ✅ Working: GUI, login, library, streaming, audio |
| **Verified** | 2026-12-07 (fresh audit at time of writing) |
| **Host** | Windows machine, WSL2 |
| **Distro** | Ubuntu 24.04.5 LTS (Noble) |
| **Kernel** | `6.18.40.1-microsoft-standard-WSL2` |
| **Client** | `spotify-client 1:1.3.4.258.gc60b10b0946a` (official Spotify APT repo) |
| **GUI** | WSLg (`DISPLAY=:0`, `WAYLAND_DISPLAY=wayland-0`), software rendering |
| **Audio** | ALSA → `libasound2-plugins` (Pulse) → WSLg `/mnt/wslg/PulseServer` → `RDPSink` → Windows |
| **Proxy** | `http://proxy.ipardes.parana:8080` → `10.15.54.15:8080` (Squid 5.7), no auth |
| **Egress** | `200.189.118.116` — Cascavel/PR, Brazil (AS19723) |
| **Daily command** | `spotify` |

> This document supersedes and extends `SPOTIFY_WSL2_CORPORATE_PROXY.md`. It is
> self-contained: keep this file alone in your code notes and you have everything.

---

## Table of contents

1. [Executive assessment](#1-executive-assessment)
2. [Risk register (what can break next)](#2-risk-register-what-can-break-next)
3. [Verified environment inventory](#3-verified-environment-inventory)
4. [Architecture and traffic map](#4-architecture-and-traffic-map)
5. [The failure chain — first pitfalls in order](#5-the-failure-chain--first-pitfalls-in-order)
6. [Proxy & environment idiosyncrasies](#6-proxy--environment-idiosyncrasies)
7. [Certificates, keys, and trust](#7-certificates-keys-and-trust)
8. [Login / OAuth in detail](#8-login--oauth-in-detail)
9. [Audio routing in detail](#9-audio-routing-in-detail)
10. [Persistence and daily operation](#10-persistence-and-daily-operation)
11. [Debugging toolkit](#11-debugging-toolkit)
12. [Error → cause → fix matrix](#12-error--cause--fix-matrix)
13. [Alternatives, dead ends, and why they lost](#13-alternatives-dead-ends-and-why-they-lost)
14. [Security and cleanup](#14-security-and-cleanup)
15. [From-scratch runbook](#15-from-scratch-runbook)
16. [Verification checklist](#16-verification-checklist)
17. [Appendix A — How the `@http` suffix was discovered](#17-appendix-a--how-the-http-suffix-was-discovered)
18. [Appendix B — Captured OAuth request shape](#18-appendix-b--captured-oauth-request-shape)
19. [Appendix C — Verification evidence (2026-12-07)](#19-appendix-c--verification-evidence-2026-12-07)
20. [Appendix D — File inventory](#20-appendix-d--file-inventory)
21. [Appendix E — Glossary](#21-appendix-e--glossary)
22. [Appendix F — References](#22-appendix-f--references)

---

## 1. Executive assessment

**Verdict: healthy.** The desktop client is fully operational and survives normal
restarts. Login, proxy routing, session persistence, audio output, and playback were
all verified end-to-end on the machine, not inferred.

The setup has **four load-bearing pieces**. Remove or corrupt any one and a specific,
recognizable failure returns:

| # | Load-bearing piece | What it enables | Failure if missing |
|---|---|---|---|
| 1 | Real `libasound2t64` (no OSS4 shim) | CEF can start | Instant crash: `undefined symbol: snd_device_name_get_hint` |
| 2 | Native proxy prefs with `@http` suffix | Raw-TCP access points + CEF requests | `accesspoint:37`, then `session:103`, blank QR |
| 3 | ALSA→Pulse bridge (`~/.asoundrc` + `libasound2-plugins`) | Sound reaches Windows | `playback_error_audio_driver` |
| 4 | WSLg Pulse `RDPSink` + browser/QR login | Audio output + account | Silence or login loop |

**What is genuinely robust**

- Proxy config lives in a single file (`~/.config/spotify/prefs`) and is declarative.
- Session auto-login is persisted under `~/.config/spotify/Users/`.
- Audio bridge is now **environment-independent**: `~/.asoundrc` pins the Pulse server
  path, so a plain `spotify` launch works even when `PULSE_SERVER` is absent.
- All native traffic was observed going to the proxy; no direct-egress bypass existed
  (`ss` showed only `10.15.54.15:8080`, no `SYN-SENT` to Spotify).

**What is fragile (by design of the environment)**

- The proxy **IP:port is pinned** in prefs. Changing networks or proxy endpoints
  breaks playback until updated.
- The `@http` suffix is **not visible in the Settings UI**, so a broken config *looks*
  correct. This was the hardest bug in the whole exercise.
- Login depends on a **time-limited OAuth flow** (`flow_ctx`) and a Windows-side
  browser or phone QR scan.
- `accounts.spotify.com`/CDN outages (`session:103` reports are widespread) can
  produce the same symptom as a local proxy bug; always check the local log first.

---

## 2. Risk register (what can break next)

| Risk | Likelihood | Impact | Detection | Mitigation |
|---|---|---|---|---|
| Corporate proxy address changes | Medium | No playback/login | `curl -x ...` fails; `ss` shows no established proxy conns | Update `network.proxy.addr` (keep `@http`) |
| Spotify update resets/changes prefs format | Low–Medium | Login/stream fails | Re-check raw prefs; `-336` in log | Re-apply prefs; verify suffix |
| On a non-corporate network | High when traveling | All network fails | Everything times out | Set `network.proxy.mode=1`; restore `2` later |
| OAuth session/token expiry | Certain eventually | Login screen | App asks to log in | QR scan (fastest) or browser flow |
| WSL/WSLg update changes Pulse socket | Low | Silence | `pactl info` fails; `RDPSink` missing | `wsl --shutdown` from Windows; re-check socket |
| Corporate TLS inspection enabled later | Low | `ERR_CERT_AUTHORITY_INVALID` | CEF error in log; cert issuer changes | Install corporate CA (system + NSS) |
| Spotify-side outage | Medium over time | `session:103` with clean local log | No `-336`, endpoints return 5xx | Wait/retry; do not "fix" a working config |
| Cache corruption | Low | Weird UI/login state | Repeated failures after clean log | Clear `~/.cache/spotify` selectively |
| Leftover fake-browser MIME handler | Certain (currently) | Clicking http/https links does nothing | `~/.config/mimeapps.list` | Keep for re-login, or remove (commands in §14) |
| Over-permissive session files | Certain (currently 644/755) | Local credential exposure | `stat` perms | `chmod 700/600` (§14) |

---

## 3. Verified environment inventory

Fresh audit output, 2026-12-07:

```text
OS            Ubuntu 24.04.5 LTS
Kernel        6.18.40.1-microsoft-standard-WSL2 (x86_64)
WSL           yes        User: augustotanaka (uid 1000)
GUI           DISPLAY=:0   WAYLAND_DISPLAY=wayland-0
Runtime       XDG_RUNTIME_DIR=/run/user/1000
Audio env     PULSE_SERVER=unix:/mnt/wslg/PulseServer
GPU           no /dev/dri → software rendering
```

| Component | Version / value |
|---|---|
| `spotify-client` | `1:1.3.4.258.gc60b10b0946a` |
| Binary | `/usr/bin/spotify` → `/usr/share/spotify/spotify` |
| `libasound2t64` | `1.2.11-1ubuntu0.6` |
| `libasound2-plugins` | `1.2.7.1-1ubuntu5` |
| `pulseaudio-utils` | `1:16.1+dfsg1-2ubuntu10.1` |
| `ca-certificates` | `20260816ubuntu0.24.04.1` |
| OSS4 shim | **absent** (correct) |
| Pulse server | `pulseaudio 17.0-25-gc3305`, default sink `RDPSink` |
| Pulse socket | `/mnt/wslg/PulseServer` (user-owned, connectable) |
| APT repo | `deb http://repository.spotify.com stable non-free` |
| APT keyring | `/etc/apt/trusted.gpg.d/spotify.gpg` |
| Key fingerprint | `E109 6BCB FF6D 4187 96DE 7851 5384 CE82 BA52 C83A` |
| Key validity | created 2025-11-21, expires 2027-02-14 |
| Session account | `augustotanakabr-user` |
| Proxy prefs | `mode=2`, `addr="10.15.54.15:8080@http"`, user/pass empty |

Running processes (plain launch, no wrappers):

```text
55750 /usr/share/spotify/spotify
55753 ...crashpad-handler...
55757 ...--type=zygote...
```

---

## 4. Architecture and traffic map

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│ WINDOWS HOST                                                                 │
│   Chrome ── OAuth page ──► http://127.0.0.1:4381 (WSL localhost forwarding)  │
│   Speakers ◄── RDP audio ◄── WSLg RDPSink                                    │
└──────────────────────────────────────────────────────────────────────────────┘
            ▲ localhost forwarding            ▲ Pulse over WSLg (RDP)
┌───────────┴─────────────────────────────────┴────────────────────────────────┐
│ UBUNTU 24.04 ON WSL2                                                         │
│                                                                              │
│  spotify (ELF)                                                               │
│  ├─ CEF / Chromium (libcef.so)                                               │
│  │    ├─ UI bundles: xpui.spa, login.spa                                     │
│  │    ├─ HTTPS: accounts, widget-content, CDN, etc.                          │
│  │    └─ renders window, QR, Settings                                        │
│  ├─ Native core                                                              │
│  │    ├─ OAuth token exchange (PKCE + DPoP)                                  │
│  │    ├─ session bootstrap (login5 / spclient)                               │
│  │    ├─ access points: raw TCP to ap-*.spotify.com:4070/443/80              │
│  │    └─ streaming (FileStreamer, up to 320 kbps)                            │
│  ├─ local OAuth callback server 127.0.0.1:4381                               │
│  └─ audio: libasound.so.2 → libasound_module_pcm_pulse.so                    │
│             → unix:/mnt/wslg/PulseServer → RDPSink → Windows                 │
│                                                                              │
│  Proxy planes                                                                │
│  ├─ HTTP-aware clients: http_proxy / https_proxy → Squid (CONNECT)           │
│  └─ Native AP/native HTTP: network.proxy.* in prefs → Squid (CONNECT)        │
└──────────────────────────────────────────────────────────────────────────────┘
                                  │
                                  ▼
                 Corporate Squid 10.15.54.15:8080
                                  │
                                  ▼
                 Internet (Spotify, Akamai, CAs, …)
```

### Layer responsibility table

| Layer | Responsibility | Symptom if wrong |
|---|---|---|
| WSLg X11/Wayland | Window rendering | No window / crash |
| CEF `libcef.so` | UI, QR, HTTPS helper calls | Blank QR, `-336`, `accounts:4` |
| Native core | OAuth, session, AP, streaming | `accesspoint:37`, `session:103` |
| Local OAuth server | Receives `?code=` on `:4381` | "Can't connect" in browser |
| Env proxy | HTTP-aware requests | Timeouts, TLS failures |
| Native proxy prefs | Raw AP TCP via CONNECT | `accesspoint:37` |
| ALSA + Pulse plugin | Audio conversion to Pulse | `playback_error_audio_driver` |
| WSLg Pulse `RDPSink` | Audio to Windows | Silence / no sink |

---

## 5. The failure chain — first pitfalls in order

This is the chronological story. It is the fastest diagnostic path for a future
troubleshooter: match the symptom, jump to the fix.

### Pitfall 0 — Snap vs. official package

| | |
|---|---|
| **Decision** | Official `spotify-client` `.deb` from Spotify's APT repo — **not** the snap |
| **Why** | Snap sandbox complicates proxy access, audio, and credential paths; the `.deb` is the vendor-supported Linux build |
| **Outcome** | Correct choice; all later fixes assume the `.deb` layout |

> Guidance: if a future setup starts from the snap, expect a different set of
> sandbox-related failures. Prefer the `.deb`.

---

### Pitfall 1 — Immediate crash: CEF cannot find an ALSA symbol

**Symptom**

```text
/usr/share/spotify/spotify: symbol lookup error:
/usr/share/spotify/libcef.so: undefined symbol: snd_device_name_get_hint
```

**Diagnosis**

`dpkg -l | grep -i oss4` showed `liboss4-salsa-asound2` — an OSS4 compatibility shim
providing a fake/partial ALSA ABI. CEF calls a real ALSA symbol the shim does not
export.

**Root cause**

Wrong ALSA provider installed instead of the real `libasound2t64`.

**Fix**

```bash
sudo apt-get install -y libasound2t64
sudo apt-get remove -y liboss4-salsa-asound2   # only if still present
```

**Verification**

```bash
dpkg -l | grep -i oss4 || echo "OK: no OSS4 shim"
```

**Lesson**

Symbol lookup errors from `libcef.so` are almost always a system library mismatch,
not a Spotify bug. Check the provider package first.

---

### Pitfall 2 — `accesspoint:37`: the proxy only covered "polite" HTTP

**Symptom**

> "A firewall may be blocking Spotify. Please update your firewall… (Error code: accesspoint:37)"

**Diagnosis**

- All HTTPS requests used the corporate proxy correctly.
- No `CONNECT ap-*.spotify.com` ever appeared at the proxy.
- Direct egress is blocked, so AP connections silently failed.
- Spotify access points use a **proprietary protocol over raw TCP** on ports
  **4070 / 443 / 80** — not HTTP/HTTPS. `http_proxy`/`https_proxy` cannot touch them.

**Root cause**

No proxy configuration for Spotify's native transport. Environment variables only
affect HTTP-aware clients.

**Fix**

Use Spotify's **built-in** proxy settings (`network.proxy.*`), not OS/env proxying:

```ini
network.proxy.mode=2
network.proxy.addr="10.15.54.15:8080@http"
```

**Result**

Error advanced from `accesspoint:37` → `session:103`: the AP path was now reachable.

**Rejected workaround**

`proxychains4` + `LD_PRELOAD` under Spotify causes a **CEF segfault**
(`Did not receive ping from zygote child`). Never use it with this client.

**Lesson**

Two planes exist: HTTP-aware traffic and raw native traffic. Both must be proxied,
by different mechanisms.

---

### Pitfall 3 — `session:103`, blank QR, and the invisible `@http`

This was the decisive bug.

**Symptom**

- Browser showed "Authentication complete", but the app failed with
  `session:103`.
- The QR panel was a blank dark square.
- Native log showed every CEF request failing:

```text
CefURLRequest to https://widget-content.spotify.com/v1/network-check failed with
  Chromium error -336 (mapped to http::Error 8)
CefURLRequest to https://accounts.spotify.com/oauth2/device/authorize failed with
  Chromium error -336 (mapped to http::Error 8)
```

**Diagnosis**

Chromium error `-336` is:

```text
NET_ERROR(NO_SUPPORTED_PROXIES, -336)
```

The prefs had:

```ini
network.proxy.addr="10.15.54.15:8080"     # WRONG
```

But Spotify stores the proxy **type as a suffix**:

```text
<host>:<port>@http      # mode 2
<host>:<port>@socks4    # mode 3
<host>:<port>@socks5    # mode 4
```

Without the suffix, Chromium received a proxy list it could not interpret, so **all**
CEF requests failed — including the network check, the QR/device-authorize call, and
the post-OAuth session bootstrap. That is why the QR was blank and why login died
right after the browser callback.

**Why it fooled everyone**

The Settings UI parses the address with `addr.split(/[:@]+/)` and displays only
host + port. A suffix-less value still **looks** like `Host 10.15.54.15 / Port 8080`.
The UI hides the very part that was broken.

**Fix**

```ini
network.proxy.addr="10.15.54.15:8080@http"
```

**Verification**

Launch with native debug logging and confirm `-336` disappears:

```bash
spotify --debug-level=MAX --log-file=/tmp/spotify-native.log
grep -i "CefURLRequest" /tmp/spotify-native.log
```

After the fix the log contained only `QR login requested ...` and no failing
`CefURLRequest` lines.

**Lesson**

- Always inspect the **raw prefs file**, never only the UI.
- `-336` is a proxy-format error, not a network reachability error.
- A blank QR is a *network* symptom, not a camera/UI symptom.

---

### Pitfall 4 — Logged in, but "Spotify can't play this right now"

**Symptom**

- Library and account load correctly.
- Pressing Play shows:
  > "Spotify can't play this right now. If you have the file on your computer you can import it."
- Native log:

```text
timeline_reporter: onClipPlaybackError: ..., error=playback_error_audio_driver
timeline_reporter: onClipPrepareError: ...
```

**Diagnosis**

- Streaming was healthy: `FileStreamer ... 320000 bps`.
- `ldd /usr/share/spotify/spotify` showed **only `libasound.so.2`** — no `libpulse`.
- WSL had no `/proc/asound/cards`, no ALSA→Pulse plugin, no `~/.asoundrc`.
- WSLg provides audio as a **PulseAudio socket** (`/mnt/wslg/PulseServer`, sink `RDPSink`).

**Root cause**

Spotify asks ALSA for a default device. With no sound card and no Pulse bridge,
ALSA has nothing to open.

**Fix**

```bash
sudo apt-get install -y libasound2-plugins pulseaudio-utils
```

```ini
# ~/.asoundrc
pcm.!default {
    type pulse
    server "unix:/mnt/wslg/PulseServer"
}
ctl.!default {
    type pulse
    server "unix:/mnt/wslg/PulseServer"
}
```

**Verification**

```bash
export PULSE_SERVER=unix:/mnt/wslg/PulseServer
pactl info                 # Default Sink: RDPSink
pactl list short sinks     # RDPSink ... SUSPENDED (idle) / RUNNING (playing)
```

A test tone via `paplay` and a raw ALSA write both reached `RDPSink`.

**Lesson**

`playback_error_audio_driver` is an output-device error, not a streaming/DRM/proxy
error. The stream is usually fine.

---

### Pitfall 5 — Audio depended on an environment variable (hardened later)

**Observation**

The app's `/proc/<pid>/environ` appeared mostly empty/mangled (see §6), so relying on
`PULSE_SERVER=...` being inherited was brittle. A launch without it produced silence.

**Hardening**

Pin the server inside `~/.asoundrc`:

```ini
pcm.!default {
    type pulse
    server "unix:/mnt/wslg/PulseServer"
}
ctl.!default {
    type pulse
    server "unix:/mnt/wslg/PulseServer"
}
```

**Proof**

Opened ALSA `default` and wrote 44,100 frames with `PULSE_SERVER` **unset**; the
frames reached `RDPSink`. That is exactly Spotify's code path.

**Result**

Plain `spotify` is sufficient; no env prefix needed.

---

### Pitfall 6 — "Log in" did nothing (no browser in WSL)

**Symptom**

Clicking **Log in** produced no browser window.

**Cause**

WSL had no browser wired to `xdg-open`/GIO.

**Workarounds**

1. **QR login (recommended):** once the proxy is correct, the QR renders; scan with
   the phone Spotify app.
2. **Capture the OAuth URL and open it in Windows Chrome.** A fake MIME handler
   records the URL; a watcher launches Chrome via PowerShell.
3. Windows Chrome then redirects to `http://127.0.0.1:4381/login`, which Windows
   forwards into WSL, and the app completes the flow.

The mechanics are in §8.3.

**Lesson**

The login callback is **local**, not a Spotify host. WSL2 localhost forwarding makes
a Windows browser a first-class login client.

---

### Pitfall 7 — `login.app.spotify.com` (red herring)

**Observation**

- The OAuth URL contains `creation_point=https://login.app.spotify.com/...`.
- Squid returns `500 ERR_CANNOT_FORWARD` for it.

**Truth**

- The hostname is **NXDOMAIN globally** (verified via Google DoH, multiple types).
- It is legacy metadata, not a live endpoint.
- Do **not** add `/etc/hosts` overrides; doing so cannot help and can confuse DNS.

**Lesson**

Verify DNS independently before assuming censorship or a local resolver bug.
`curl 'https://dns.google/resolve?name=<host>&type=A'` is the control.

---

### Pitfall 8 — Diagnosing `session:103` when it is *not* local

`session:103` had a concrete local cause here (`-336`). But it is also a widespread
client-side/server-side error in 2026. Rule:

1. Check the native log for `CefURLRequest ... -336` (or any `-336`).
2. If present → proxy-format bug → fix `@http`.
3. If absent → suspect Spotify-side outage, bad build, or corrupt state:
   retry, update, clear cache, and only then consider a downgrade.

Do not "fix" a working proxy configuration because of a transient server error.

---

## 6. Proxy & environment idiosyncrasies

The non-obvious behaviors that cost the most time. Treat this as the "gotchas" list.

### 6.1 Two independent proxy planes

| Traffic | Mechanism | Where configured |
|---|---|---|
| HTTPS from CEF and HTTP-aware code | `http_proxy` / `https_proxy` | Shell environment |
| Native access points + native HTTP | `network.proxy.*` | `~/.config/spotify/prefs` or Settings UI |
| APT | `Acquire::http(s)::Proxy` | `/etc/apt/apt.conf.d/95proxies` and `95proxy` |

`http_proxy` **cannot** proxy raw TCP. This is the single most important fact in the
whole setup.

### 6.2 The `@http` suffix is invisible in the UI

- Stored value: `host:port@http`
- UI display: `host` + `port` only
- Consequence: a broken config looks correct
- Always verify the raw prefs file

### 6.3 Mode enum (from the client's own bundle)

| Value | Meaning |
|---|---|
| `0` | Autodetect settings |
| `1` | No proxy |
| `2` | **HTTP** |
| `3` | SOCKS4 |
| `4` | SOCKS5 |

### 6.4 Squid behavior observed

| Request | Result |
|---|---|
| `CONNECT accounts.spotify.com:443` | `200 Connection established` |
| `CONNECT ap-gue1.spotify.com:4070` | `200` (non-standard port allowed) |
| `CONNECT ap-gue1.spotify.com:443` | `200` |
| `CONNECT login.app.spotify.com:443` | `500 ERR_CANNOT_FORWARD` (host is NXDOMAIN) |
| Direct connection (no proxy) | Blocked / `SSL_ERROR_SYSCALL` |

### 6.5 Address choice: IP vs DNS

Prefs use the **IP** `10.15.54.15` to avoid depending on internal DNS. The name
`proxy.ipardes.parana` resolves to the same IP. Either works; the IP is more resilient
to resolver hiccups but more sensitive to proxy IP changes.

### 6.6 Proxy auth fields are *proxy* auth

`network.proxy.user` / `network.proxy.pass` are for authenticating to the proxy.
They are **not** Spotify credentials. This proxy is unauthenticated, so both stay
empty. Spotify credentials belong only in the browser/QR flow.

### 6.7 `no_proxy` does not save you

`no_proxy=localhost,127.0.0.1,10.8.8.2,.ipardes.parana,::1` affects HTTP-aware
clients. It does not exempt raw AP sockets. Native prefs apply regardless.

### 6.8 Observed PAC-like behavior

Environment notes: `*.pr.gov.br` goes direct; everything else uses the proxy. This
does not affect Spotify because its native config is explicit.

### 6.9 CEF error mapping

| Code | Name | Meaning |
|---|---|---|
| `-105` | `ERR_NAME_NOT_RESOLVED` | DNS failure |
| `-111` | `ERR_TUNNEL_CONNECTION_FAILED` | Squid CONNECT failed |
| `-336` | `ERR_NO_SUPPORTED_PROXIES` | **Bad/missing proxy type suffix** |
| `-337` | `ERR_HTTP2_PROTOCOL_ERROR` | HTTP/2 problem (rare here) |

### 6.10 Environment quirks specific to this host

- **`/proc/<pid>/environ` is unreliable.** For Spotify processes it reads as mostly
  NUL bytes while `/proc/<pid>/cmdline` is intact — the app rewrites process memory.
  Consequence: do **not** trust `tr '\0' '\n' < /proc/pid/environ` to audit Spotify's
  environment; verify behavior instead (audio test, logs, sockets).
- **No `/dev/dri`.** Chromium renders in software. If the UI misbehaves, try
  `spotify --disable-gpu`.
- **No keyring required.** There was no `gnome-keyring`/Secret Service, yet login and
  session persistence worked. The keyring was a red herring for `session:103`.
- **Pulse sink idles as `SUSPENDED`.** That is normal when nothing plays; it becomes
  `RUNNING` on playback.
- **`pactl` can transiently time out** while Spotify opens the sink. Retry once before
  concluding the audio server is broken.
- **`Pause:User` is not a fault.** A pause logged as `ConductorImpl::pause` /
  `conductor:Pause:User` means a user/remote pause (UI, phone, Connect), not an audio
  driver failure.
- **Clock/DPoP skew was ruled out.** System time matched internet `Date` headers, so
  DPoP signing was not the problem.

### 6.11 DNS controls are mandatory for "blocked host" claims

```bash
curl -sS 'https://dns.google/resolve?name=login.app.spotify.com&type=A'
# {"Status":3,...}  → NXDOMAIN, authoritative, not local censorship
```

`dns.google` itself presented a genuine certificate, so the control was trustworthy.

---

## 7. Certificates, keys, and trust

### 7.1 APT signing key (package trust)

**Deployed layout (what actually works here):**

```text
/etc/apt/trusted.gpg.d/spotify.gpg
/etc/apt/sources.list.d/spotify.list   →  deb http://repository.spotify.com stable non-free
```

**Modern recommended layout:**

```text
/etc/apt/keyrings/spotify.gpg
deb [signed-by=/etc/apt/keyrings/spotify.gpg] https://repository.spotify.com stable non-free
```

**Current key (verified):**

```text
pub   rsa4096 2025-11-21 [SC] [expires: 2027-02-14]
      E109 6BCB FF6D 4187 96DE  7851 5384 CE82 BA52 C83A
uid   Spotify Public Repository Signing Key <tux@spotify.com>
```

Key facts worth remembering:

- The **old** key `7A3A762FAFD4A51F` expired **2024-02-07** → `apt update` signature
  failures.
- The current key ID is `5384CE82BA52C83A`.
- The published key URL
  `https://download.spotify.com/debian/pubkey_5384CE82BA52C83A.gpg` returned
  HTTP 200 (1,187 bytes) through the proxy at verification time.
- Always confirm the fingerprint before trusting the repo.

### 7.2 TLS trust for Spotify endpoints

Observed on 2026-12-07 (all through the proxy, no interception):

| Host | Subject | Issuer | Validity |
|---|---|---|---|
| `accounts.spotify.com` | `CN=accounts.spotify.com` | `Certainly Intermediate R1` | 2026-11-27 → 2026-12-27 |
| `login5.spotify.com` | `O=Spotify AB, CN=*.spotify.com` | `DigiCert Global G2 TLS RSA SHA256 2020 CA1` | 2026-07-09 → 2027-01-23 |

Notes:

- Spotify uses multiple public CAs (Certainly, DigiCert). The issuer varying between
  hosts is normal, not evidence of interception.
- The system CA bundle was the standard Ubuntu set, with **no custom corporate CA**
  in `/usr/local/share/ca-certificates/`.
- `dns.google` presented a genuine Google Trust Services certificate, confirming the
  DNS control path was not MITM'd.
- Conclusion: **no TLS interception** was in play for these hosts.

### 7.3 If your corporate proxy *does* inspect TLS

Symptoms: `ERR_CERT_AUTHORITY_INVALID`, or the issuer becomes your corporate CA.

1. Install the corporate root CA at the system level:

   ```bash
   sudo cp corporate-ca.crt /usr/local/share/ca-certificates/
   sudo update-ca-certificates
   ```

2. CEF/Chromium on Linux uses the **NSS** database; add the CA there too:

   ```bash
   sudo apt-get install -y libnss3-tools
   certutil -d sql:$HOME/.pki/nssdb -A -t "C,," -n "Corporate CA" -i corporate-ca.crt
   ```

3. Never use `--ignore-certificate-errors` as a permanent fix.

### 7.4 Certificate verification commands

```bash
# What certificate does Spotify actually present through the proxy?
openssl s_client -proxy proxy.ipardes.parana:8080 \
  -connect login5.spotify.com:443 -servername login5.spotify.com </dev/null 2>/dev/null \
  | openssl x509 -noout -issuer -subject -dates

# APT key fingerprint
gpg --show-keys --with-fingerprint /etc/apt/trusted.gpg.d/spotify.gpg
```

---

## 8. Login / OAuth in detail

### 8.1 Sequence when "Log in" is clicked

1. Client builds an OAuth URL with **PKCE** (`S256`) + **DPoP** (`dpop_jkt`) and a
   time-limited `flow_ctx`.
2. Starts a local HTTP server on `127.0.0.1:4381`.
3. Opens the URL in the default browser (or shows QR).
4. After auth, the browser is redirected to:

   ```text
   http://127.0.0.1:4381/login?code=...&state=...
   ```

5. App exchanges the code at `accounts.spotify.com/api/token` (DPoP-bound).
6. Native core bootstraps the session (`login5` / `spclient`) and connects to an AP.
7. Session persists under `~/.config/spotify/Users/<account>-user/`.

### 8.2 Why a Windows browser works

WSL2 forwards Windows `127.0.0.1` into the WSL network namespace. A Windows Chrome
hitting `http://127.0.0.1:4381/...` reaches the Spotify listener inside WSL.

Verify while a flow is pending:

```bash
ss -tlnp | grep 4381
# LISTEN 127.0.0.1:4381 users:(("spotify",pid=...))
curl.exe -s -o NUL -w '%{http_code}\n' http://127.0.0.1:4381/
```

### 8.3 Option A — QR login (recommended)

Once `@http` is correct, the QR renders. Phone Spotify → scan → approve. This avoids
browser wiring and `flow_ctx` races. Fastest reliable path.

### 8.4 Option B — Fake handler + Windows Chrome watcher

Used when WSL had no browser. Reusable if you ever need a re-login.

Fake binaries:

```bash
mkdir -p /tmp/opencode/fakebin
cat > /tmp/opencode/fakebin/xdg-open <<'EOF'
#!/bin/sh
echo "$(date -Is) xdg-open $*" >> /tmp/opencode/browser-urls.log
exit 0
EOF
cat > /tmp/opencode/fakebin/gio <<'EOF'
#!/bin/sh
case "$1" in
  open|launch) echo "$(date -Is) gio $*" >> /tmp/opencode/browser-urls.log; exit 0 ;;
esac
exec /usr/bin/gio "$@"
EOF
chmod +x /tmp/opencode/fakebin/xdg-open /tmp/opencode/fakebin/gio

cat > /tmp/opencode/fakebin/fakebrowser <<'EOF'
#!/bin/sh
echo "$(date -Is) fakebrowser $*" >> /tmp/opencode/browser-urls.log
exit 0
EOF
chmod +x /tmp/opencode/fakebin/fakebrowser
```

MIME registration (still present on this machine — see §14):

```bash
cat > ~/.local/share/applications/fakebrowser.desktop <<'EOF'
[Desktop Entry]
Type=Application
Name=Fake Browser (capture)
Exec=/tmp/opencode/fakebin/fakebrowser %u
MimeType=x-scheme-handler/http;x-scheme-handler/https;
NoDisplay=true
Terminal=false
EOF

cat > ~/.config/mimeapps.list <<'EOF'
[Default Applications]
x-scheme-handler/http=fakebrowser.desktop
x-scheme-handler/https=fakebrowser.desktop
x-scheme-handler/spotify=spotify.desktop
EOF
```

Watcher:

```bash
cat > /tmp/opencode/watch-login.sh <<'EOF'
#!/bin/bash
LOG=/tmp/opencode/browser-urls.log
touch "$LOG"
BASE=$(wc -l < "$LOG")
for i in $(seq 1 300); do
  sleep 1
  N=$(wc -l < "$LOG")
  if [ "$N" -gt "$BASE" ]; then
    URL=$(tail -n +$((BASE+1)) "$LOG" | grep -o 'https://accounts\.spotify\.com[^ ]*' | tail -1)
    if [ -n "$URL" ]; then
      powershell.exe -NoProfile -Command "Start-Process -FilePath '$URL'" >/dev/null 2>&1
      exit 0
    fi
  fi
done
EOF
chmod +x /tmp/opencode/watch-login.sh
```

Launch Spotify with the capture PATH (only for the login run):

```bash
setsid env DISPLAY=:0 "PATH=/tmp/opencode/fakebin:$PATH" \
  /usr/bin/spotify > /tmp/opencode/spotify.log 2>&1 < /dev/null &
```

### 8.5 Option C — Manual URL copy

If you prefer no automation: read the URL from `browser-urls.log` (or the app log),
paste it into Windows Chrome, and finish. The callback still lands on `:4381`.

### 8.6 Timing

`flow_ctx` expires. If the page sits too long, the app discards the flow and you must
click **Log in** again for a fresh URL. QR avoids this race.

### 8.7 Session persistence

After success, credentials live in `~/.config/spotify/Users/<account>-user/` and the
app auto-logs in on subsequent launches (verified). Tokens refresh until they expire;
a long enough gap requires a new login.

---

## 9. Audio routing in detail

### 9.1 Why the bridge exists

| Fact | Consequence |
|---|---|
| Spotify links only `libasound.so.2` | It speaks ALSA, not Pulse directly |
| WSL has no `/proc/asound/cards` | No hardware ALSA device exists |
| WSLg exposes audio as Pulse at `/mnt/wslg/PulseServer` | Need an ALSA→Pulse plugin |
| `libasound_module_pcm_pulse.so` provides that | Install `libasound2-plugins` |

Without the bridge: `playback_error_audio_driver`.

### 9.2 Config (hardened)

```ini
# ~/.asoundrc
# Pin the server so audio works even if PULSE_SERVER is unset or env is mangled.
pcm.!default {
    type pulse
    server "unix:/mnt/wslg/PulseServer"
}
ctl.!default {
    type pulse
    server "unix:/mnt/wslg/PulseServer"
}
```

### 9.3 Verification levels

| Level | Command | Expected |
|---|---|---|
| Server reachable | `PULSE_SERVER=... pactl info` | `Default Sink: RDPSink` |
| Sink exists | `pactl list short sinks` | `RDPSink ... SUSPENDED/RUNNING` |
| Tone via Pulse | `paplay test.wav` | Audible on Windows |
| Tone via ALSA (Spotify's path) | ctypes `snd_pcm_open("default")` + write | 44,100 frames, audible |
| App stream | `pactl list short sink-inputs` while playing | `float32le 2ch 44100Hz` |
| Playback status | `gdbus ... PlaybackStatus` | `Playing` sustained |

The ctypes test (no extra packages needed):

```bash
env -u PULSE_SERVER python3 - <<'PY'
import ctypes, ctypes.util, math, struct
alsa = ctypes.CDLL(ctypes.util.find_library("asound"))
alsa.snd_pcm_open.argtypes=[ctypes.POINTER(ctypes.c_void_p), ctypes.c_char_p, ctypes.c_int, ctypes.c_int]
alsa.snd_pcm_set_params.argtypes=[ctypes.c_void_p, ctypes.c_int, ctypes.c_int, ctypes.c_uint, ctypes.c_uint, ctypes.c_int, ctypes.c_uint]
alsa.snd_pcm_writei.argtypes=[ctypes.c_void_p, ctypes.c_void_p, ctypes.c_ulong]
alsa.snd_strerror.restype=ctypes.c_char_p
FMT_S16_LE, ACCESS_RW = 2, 3
pcm = ctypes.c_void_p()
assert alsa.snd_pcm_open(ctypes.byref(pcm), b"default", 0, 0) >= 0
assert alsa.snd_pcm_set_params(pcm, FMT_S16_LE, ACCESS_RW, 2, 44100, 1, 200000) >= 0
frames = b"".join(
    struct.pack("<hh", s, s)
    for s in (int(9000 * math.sin(2 * math.pi * 440 * i / 44100)) for i in range(44100))
)
buf = ctypes.create_string_buffer(frames)
print("writei ->", alsa.snd_pcm_writei(pcm, buf, 44100))
alsa.snd_pcm_drain(pcm); alsa.snd_pcm_close(pcm)
PY
```

### 9.4 MPRIS playback test (talk to the running app)

```bash
D=org.mpris.MediaPlayer2.spotify
O=/org/mpris/MediaPlayer2
P=org.mpris.MediaPlayer2.Player

gdbus call --session --dest $D --object-path $O \
  --method org.freedesktop.DBus.Properties.Get $P PlaybackStatus

gdbus call --session --dest $D --object-path $O --method $P.Play

gdbus call --session --dest $D --object-path $O \
  --method org.freedesktop.DBus.Properties.Get $P Metadata | head -3
```

Observed healthy playback log sequence:

```text
AudioRendererImpl ... format [32-bit-float-pcm, 44100 Hz] driver [default/music]
AudioBufferedSinkImpl::markStartPlayback: want now 1
AudioRendererImpl ... started driver playback
onClipStarted ... is_paused: false
StreamReporter ... playback_state=active
```

### 9.5 Audio troubleshooting

| Symptom | Check / fix |
|---|---|
| `playback_error_audio_driver` | Is `libasound2-plugins` installed? `~/.asoundrc` present with `server`? |
| `pactl` cannot connect | Wrong `PULSE_SERVER`; WSLg stopped; `wsl --shutdown` and reopen |
| No sinks | Windows output device missing/disabled |
| Sink `SUSPENDED` when idle | Normal; becomes `RUNNING` during playback |
| Sink `RUNNING` but silent | Windows output device/volume; `pactl set-default-sink RDPSink` |
| Stutter | WSLg/RDP audio latency; reduce load |
| Played ~1 s then paused, log says `Pause:User` | Not a fault — user/remote pause |
| `pactl` timeout once | Retry; transient while the sink opens |

---

## 10. Persistence and daily operation

### 10.1 What survives a restart

| Item | Location | Survives? |
|---|---|---|
| Proxy config app | `~/.config/spotify/prefs` | ✅ |
| Login session | `~/.config/spotify/Users/<account>-user/` | ✅ (until token expiry) |
| Audio bridge | `~/.asoundrc` | ✅ |
| ALSA plugin/tools | system packages | ✅ |
| WSLg Pulse socket | `/mnt/wslg/PulseServer` | ✅ recreated |
| `PULSE_SERVER` | WSLg session env | ✅ (no longer required) |
| Queue/resume point | Spotify cache | ✅ usually |

### 10.2 Not required for daily use

- Fake browser handlers / watcher (only for one-time login)
- `env ...` launch prefix (audio server is pinned)
- `--debug-level` / `--log-file` (troubleshooting only)

### 10.3 Verified plain launch

```bash
spotify
```

Observed: window on WSLg, auto-login, no `-336`, no audio-driver error, active
`sink-input` to `RDPSink`, and `PlaybackStatus=Playing` sustained for 16+ seconds in
the verification run.

### 10.4 Leaving / returning to the corporate network

Prefs pin the corporate proxy. Off-network Spotify fails. Switch:

```ini
# Off corporate network
network.proxy.mode=1

# Back on corporate network
network.proxy.mode=2
network.proxy.addr="10.15.54.15:8080@http"
```

Keep the `@http` suffix always; only `mode` changes.

### 10.5 After a Spotify upgrade

1. Check raw prefs still contain `mode=2` and `...@http`.
2. Launch, confirm no `CefURLRequest ... -336`.
3. Play a track; confirm `sink-input` exists.
4. Re-apply prefs if the updater rewrote them.

### 10.6 After a WSL update / `wsl --shutdown`

1. `pactl info` → `Default Sink: RDPSink`.
2. If missing, reopen WSL (WSLg restarts) or reboot Windows.
3. Plain `spotify` still reads the same prefs/session/asoundrc.

---

## 11. Debugging toolkit

### 11.1 Native debug logging (best tool)

```bash
spotify --debug-level=MAX --log-file=/tmp/spotify-native.log
```

| Flag | Meaning |
|---|---|
| `--debug-level=OFF\|MAX\|<0-8>` | Native verbosity |
| `--log-file=<path>` | Write native log |
| `--show-console` | Also console |

### 11.2 Log lines that matter

| Line | Meaning |
|---|---|
| `CefURLRequest ... failed with Chromium error -336` | Bad proxy type/fmt |
| `QR login requested ...` | QR flow started |
| `Access allowance changed ... online: 1 ...` | Connectivity policy up |
| `websocket: received message with ident: ...` | Dealer working |
| `FileStreamer file average bitrate: 320000` | Audio stream healthy |
| `AudioRendererImpl ... started driver playback` | Audio output opened |
| `playback_error_audio_driver` | Audio output failed |
| `ConductorImpl::pause` + `Pause:User` | User/remote pause, not a fault |
| `ConnectManager cluster changed` | Connect state working |

### 11.3 Socket checks

```bash
# All Spotify sockets should point at the proxy
ss -tnp | grep -i spotify

# OAuth callback listener during login
ss -tlnp | grep 4381

# Any direct bypass attempts (should be none)
ss -tn state syn-sent | grep -v 10.15.54.15
```

Healthy example (verified):

```text
ESTAB  10.8.8.70:45150  10.15.54.15:8080  users:(("spotify",...))
ESTAB  10.8.8.70:45508  10.15.54.15:8080  users:(("spotify",...))
```

### 11.4 Endpoint probes

```bash
PX=http://proxy.ipardes.parana:8080
for u in https://accounts.spotify.com/ https://apresolve.spotify.com/ \
         https://login5.spotify.com/ https://widget-content.spotify.com/v1/network-check; do
  curl -sS -x "$PX" -o /dev/null -w "$u -> %{http_code}\n" --max-time 20 "$u"
done
```

Expected at verification time: `307`, `200`, `404` (root path; service is alive), `200`.

### 11.5 Raw AP CONNECT test

```bash
exec 3<>/dev/tcp/10.15.54.15/8080
printf 'CONNECT ap-gue1.spotify.com:4070 HTTP/1.1\r\nHost: ap-gue1.spotify.com:4070\r\n\r\n' >&3
head -1 <&3
exec 3<&- 3>&-
# HTTP/1.1 200 Connection established
```

### 11.6 MPRIS control

```bash
D=org.mpris.MediaPlayer2.spotify; O=/org/mpris/MediaPlayer2; P=org.mpris.MediaPlayer2.Player
gdbus call --session --dest $D --object-path $O --method $P.Play
gdbus call --session --dest $D --object-path $O --method org.freedesktop.DBus.Properties.Get $P PlaybackStatus
```

---

## 12. Error → cause → fix matrix

| Error / symptom | Most likely cause | Fix |
|---|---|---|
| `undefined symbol: snd_device_name_get_hint` | OSS4 ALSA shim | install `libasound2t64`; remove `liboss4-salsa-asound2` |
| No Spotify window | WSLg/DISPLAY | check `DISPLAY=:0`, `xlsclients` |
| "Log in" does nothing | No browser/handler | QR, or fake handler + Windows Chrome |
| `accesspoint:37` firewall banner | AP raw TCP bypasses proxy | `mode=2` + `...@http` |
| `session:103` + `-336` in log | proxy addr missing `@http` | add suffix; restart |
| Blank/dark QR | same `-336` | fix suffix; confirm no `-336` |
| `session:103` **without** `-336` | Spotify outage / bad build / dirty state | retry, update, clear cache, downgrade only if confirmed |
| `accounts:4` no internet | CEF proxy failure | check `-336`, env proxy, `curl -x` |
| "can't play this right now" + `playback_error_audio_driver` | No ALSA→Pulse bridge | `libasound2-plugins`, `~/.asoundrc` |
| Plays but no sound | wrong sink/server/Windows output | `pactl info`, set default sink |
| Played then paused, `Pause:User` | user/Connect pause | not a bug |
| `CONNECT login.app.spotify.com` → 500 | host is NXDOMAIN | ignore |
| APT `NO_PUBKEY` / expired key | old Spotify key | install current key |
| Login screen returns after restart | flow timed out / session not saved | retry promptly; check `Users/` |
| Crash under proxychains4 | LD_PRELOAD + multi-process CEF | don't use proxychains |
| `pactl` timeout | transient sink open | retry |
| `/proc/pid/environ` empty | app rewrites memory | ignore; test behavior instead |

---

## 13. Alternatives, dead ends, and why they lost

| Strategy | Verdict | Reason |
|---|---|---|
| Official `.deb` repo | ✅ chosen | vendor build, clean proxy/audio integration |
| Snap | ❌ rejected | sandbox/proxy/audio complications |
| Web player only | ⚠️ fallback | not a desktop client; user wanted full GUI |
| `proxychains4` + Spotify | ❌ crash | LD_PRELOAD breaks CEF multi-process (zygote ping) |
| `/etc/hosts` + socat relay for APs | ❌ unnecessary | root + moving parts; native proxy is built-in |
| DNS override for `login.app.spotify.com` | ❌ pointless | host genuinely does not exist |
| Spotify creds in Proxy Settings | ❌ wrong | those are proxy auth fields |
| `--ignore-certificate-errors` | ❌ insecure/needless | certs were genuine |
| Downgrade client | ⚠️ last resort | only if `-336` absent and outage/build suspected |
| `xdg-open`/`wslu` | ⚠️ workable | no browser wired; watcher/QR more deterministic |
| Native proxy prefs with `@http` | ✅ winner | correct for both CEF and raw AP |

**Decision log**

1. Verify proxy/TLS reachability *before* downloading → done.
2. Prefer vendor `.deb` → done.
3. Fix crash with real ALSA → done.
4. Proxy raw TCP via native prefs, not LD_PRELOAD → done.
5. Diagnose the invisible suffix → done.
6. Bridge ALSA→WSLg Pulse → done.
7. Harden audio to be env-independent → done.
8. Login via QR/browser callback → done.
9. Verify plain `spotify` + sustained playback → done.

---

## 14. Security and cleanup

### 14.1 Current leftovers to be aware of

| Item | Current state | Recommendation |
|---|---|---|
| `~/.config/mimeapps.list` | `http/https → fakebrowser.desktop` | Keep only if you plan another browser login; else remove |
| `~/.local/share/applications/fakebrowser.desktop` | exists | delete if not needed |
| `/tmp/opencode/fakebin/*` | capture scripts | safe to delete after login |
| Prefs permissions | `644` | `chmod 600` |
| `Users/` directory | `755` | `chmod 700` and tighten files |
| Debug logs | may contain URLs/metadata | delete when done |

**Clean the browser capture** (if you no longer need it):

```bash
rm -f ~/.local/share/applications/fakebrowser.desktop
# Edit ~/.config/mimeapps.list and remove the http/https=fakebrowser.desktop lines
rm -rf /tmp/opencode/fakebin /tmp/opencode/watch-login.sh
```

**Tighten session permissions:**

```bash
chmod 700 ~/.config/spotify/Users
chmod 700 ~/.config/spotify/Users/*-user
chmod 600 ~/.config/spotify/Users/*-user/* 2>/dev/null
chmod 600 ~/.config/spotify/prefs
```

> Note: the fake handler is harmless (it only logs URLs), but it means clicking any
> http/https link on the Linux side silently does nothing. Remove it once the login is
> stable.

### 14.2 Secrets handling

- Session material under `Users/` is credential-equivalent — never commit it.
- Captured OAuth URLs contain one-time `flow_ctx`, PKCE challenge, and `dpop_jkt` —
  treat as ephemeral/sensitive.
- Proxy user/pass fields are proxy-only; leave empty on an unauthenticated proxy.
- Prefer HTTPS for the APT repo; verify the signing fingerprint.
- Do not disable certificate verification.

### 14.3 What not to commit

```
~/.config/spotify/Users/
~/.cache/spotify/
/tmp/opencode/*.log
```

---

## 15. From-scratch runbook

> `sudo` steps require the user's password. Run them in the Ubuntu terminal.

### Step 0 — Prove the proxy path first

```bash
env | grep -i proxy
curl -sS -x http://proxy.ipardes.parana:8080 -o /dev/null \
  -w 'accounts -> %{http_code}\n' https://accounts.spotify.com/
curl -sS -x http://proxy.ipardes.parana:8080 -o /dev/null \
  -w 'apresolve -> %{http_code}\n' https://apresolve.spotify.com/
```

Expect `307`/`200`-class, not `000`.

APT proxy (if needed):

```bash
grep -Rni proxy /etc/apt/apt.conf.d/
# Acquire::http::Proxy "http://proxy.ipardes.parana:8080";
```

### Step 1 — Prerequisites

```bash
sudo apt-get update
sudo apt-get install -y ca-certificates curl gnupg
```

### Step 2 — Spotify APT repo (current key)

```bash
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://download.spotify.com/debian/pubkey_5384CE82BA52C83A.gpg \
  | sudo gpg --dearmor --yes -o /etc/apt/keyrings/spotify.gpg
gpg --show-keys --with-fingerprint /etc/apt/keyrings/spotify.gpg
# expect 5384 CE82 BA52 C83A

echo 'deb [signed-by=/etc/apt/keyrings/spotify.gpg] https://repository.spotify.com stable non-free' \
  | sudo tee /etc/apt/sources.list.d/spotify.list
sudo apt-get update
```

Legacy layout also works (this machine): key in `trusted.gpg.d`, repo over `http`.

### Step 3 — Install client

```bash
sudo apt-get install -y spotify-client
spotify --version
```

### Step 4 — Real ALSA (fix CEF crash)

```bash
sudo apt-get install -y libasound2t64
sudo apt-get remove -y liboss4-salsa-asound2   # only if present
dpkg -l | grep -i oss4 || echo "OK"
```

### Step 5 — Audio bridge

```bash
sudo apt-get install -y libasound2-plugins pulseaudio-utils
cat > ~/.asoundrc <<'EOF'
# WSLg: ALSA default → WSLg Pulse server (env-independent)
pcm.!default {
    type pulse
    server "unix:/mnt/wslg/PulseServer"
}
ctl.!default {
    type pulse
    server "unix:/mnt/wslg/PulseServer"
}
EOF
export PULSE_SERVER=unix:/mnt/wslg/PulseServer
pactl info
pactl list short sinks
```

### Step 6 — Native proxy prefs

Stop Spotify first (it rewrites prefs on exit), then:

```bash
cp -a ~/.config/spotify/prefs ~/.config/spotify/prefs.bak.$(date +%s)
grep -vE '^network\.proxy\.' ~/.config/spotify/prefs > ~/.config/spotify/prefs.tmp \
  && mv ~/.config/spotify/prefs.tmp ~/.config/spotify/prefs
cat >> ~/.config/spotify/prefs <<'EOF'
network.proxy.mode=2
network.proxy.addr="10.15.54.15:8080@http"
network.proxy.user=""
network.proxy.pass=""
EOF
grep -E '^network\.proxy' ~/.config/spotify/prefs
```

UI alternative: **Settings → Proxy Settings → HTTP / host / port**, leave user/pass
empty, then **Restart App**.

### Step 7 — Launch plain

```bash
spotify
```

If rendering is glitchy (no `/dev/dri`): `spotify --disable-gpu`.

### Step 8 — Log in

- **Recommended:** scan the QR with the phone app.
- **Fallback:** fake handler + Windows Chrome + `:4381` callback (§8.4).
- Finish promptly; `flow_ctx` expires.

### Step 9 — Verify playback

```bash
pactl list short sinks
pactl list short sink-inputs     # while playing
```

Optional MPRIS check:

```bash
gdbus call --session --dest org.mpris.MediaPlayer2.spotify \
  --object-path /org/mpris/MediaPlayer2 \
  --method org.mpris.MediaPlayer2.Player.Play
```

---

## 16. Verification checklist

- [ ] `spotify-client` installed from the official repo.
- [ ] `dpkg -l | grep -i oss4` is empty.
- [ ] `~/.config/spotify/prefs` has `mode=2` and `addr="…@http"`.
- [ ] Native log has **no** `CefURLRequest ... -336`.
- [ ] QR renders, or browser callback completes.
- [ ] `~/.config/spotify/Users/<account>-user/` exists.
- [ ] `pactl info` → `Default Sink: RDPSink`.
- [ ] Tone is audible on Windows (`paplay` or ALSA test).
- [ ] Plain `spotify` auto-logs in.
- [ ] Playback sustains; `pactl list short sink-inputs` shows a stream.
- [ ] `ss -tnp | grep spotify` shows only proxy connections.
- [ ] No `SYN-SENT` to non-proxy addresses.
- [ ] Off-network switch procedure understood (`mode=1` ↔ `mode=2`).

---

## 17. Appendix A — How the `@http` suffix was discovered

The format is undocumented in the UI. It was extracted from the client's own login
bundle:

```bash
unzip -l /usr/share/spotify/Apps/login.spa | head

python3 - <<'PY'
import zipfile, re
z = zipfile.ZipFile("/usr/share/spotify/Apps/login.spa")
d = z.read("login.js").decode("utf-8", "ignore")
for m in re.finditer(r"network\.proxy\.(mode|addr|user|pass)", d):
    print(d[max(0, m.start()-300):m.end()+300])
PY
```

The address builder:

```js
let TT = (e, t, n) => {
  let r = `${e}:${t}`;
  switch (n) {
    case 2: r += "@http";   break;
    case 3: r += "@socks4"; break;
    case 4: r += "@socks5";
  }
  return r;
};
```

The mode enum:

```js
[{enumKey:"auto-detect", enumValue:0},
 {enumKey:"no-proxy",    enumValue:1},
 {enumKey:"http",        enumValue:2},
 {enumKey:"socks4",      enumValue:3},
 {enumKey:"socks5",      enumValue:4}]
```

The UI parser that hides the suffix:

```js
let [t = "", n = ""] = e?.split(/[:@]+/) || [];   // host, port only
```

---

## 18. Appendix B — Captured OAuth request shape

Sanitized, one-time values removed:

```text
https://accounts.spotify.com/oauth2/v2/auth
  ?client_id=65b708073fc0480ea92a077233ca87bd
  &response_type=code
  &redirect_uri=http%3A%2F%2F127.0.0.1%3A4381%2Flogin
  &scope=app-remote-control,playlist-modify,...,user-top-read
  &code_challenge_method=S256
  &code_challenge=<one-time>
  &flow_ctx=<uuid>%3A<timestamp>
  &dpop_jkt=<one-time>
  &utm_source=spotify&utm_medium=desktop-linux&utm_campaign=organic
  &creation_flow=desktop
  &creation_point=https%3A%2F%2Flogin.app.spotify.com%2F...
```

Key facts:

- `redirect_uri` is **localhost**, not a Spotify host.
- PKCE `S256` protects the code exchange.
- `dpop_jkt` binds tokens to a key; clock must be sane.
- `creation_point` references a dead host; it is metadata only.

---

## 19. Appendix C — Verification evidence (2026-12-07)

### Proxy/endpoint matrix (through `http://proxy.ipardes.parana:8080`)

```text
accounts.spotify.com/                       HTTP 307  HTTP/2
apresolve.spotify.com/                      HTTP 200  HTTP/2
login5.spotify.com/                         HTTP 404  HTTP/2   (service alive)
spclient.wg.spotify.com/                    HTTP 404  HTTP/2   (service alive)
widget-content.spotify.com/v1/network-check HTTP 200  HTTP/2
crashdump.spotify.com/                      HTTP 200  HTTP/2
```

### Squid CONNECT

```text
CONNECT ap-gue1.spotify.com:4070 → HTTP/1.1 200 Connection established
```

### Egress identity

```json
{"ip":"200.189.118.116","city":"Cascavel","region":"Paraná","country":"BR",
 "org":"AS19723 CIA. DE TECNOL. DA INFOR. E COMUNICAÇÃO DO PARANÁ"}
```

### TLS

```text
accounts.spotify.com
  subject=CN=accounts.spotify.com
  issuer=C=US, O=Certainly, CN=Certainly Intermediate R1
  notBefore=Nov 27 04:12:10 2026 GMT  notAfter=Dec 27 04:12:09 2026 GMT

login5.spotify.com
  subject=C=SE, L=Stockholm, O=Spotify AB, CN=*.spotify.com
  issuer=C=US, O=DigiCert Inc, CN=DigiCert Global G2 TLS RSA SHA256 2020 CA1
  notBefore=Jul  9 00:00:00 2026 GMT  notAfter=Jan 23 23:59:59 2027 GMT
```

### DNS control

```text
login.app.spotify.com A → {"Status":3,...}   (NXDOMAIN, authoritative)
```

### Sockets (healthy)

```text
ESTAB 10.8.8.70:45150 → 10.15.54.15:8080  users:(("spotify",pid=55778))
ESTAB 10.8.8.70:45508 → 10.15.54.15:8080  users:(("spotify",pid=55750))
ESTAB 10.8.8.70:45556 → 10.15.54.15:8080  users:(("spotify",pid=55750))
... (all established connections target the proxy)
no SYN-SENT to non-proxy addresses
```

### Audio

```text
pactl info:
  Server Name: pulseaudio
  Server Version: 17.0-25-gc3305
  Default Sink: RDPSink
  Default Source: RDPSource

pactl list short sinks:
  1  RDPSink  module-rdp-sink.c  s16le 2ch 44100Hz  SUSPENDED (idle) / RUNNING

during playback:
  sink-input: float32le 2ch 44100Hz → RDPSink

ALSA test with PULSE_SERVER unset:
  snd_pcm_open("default") OK
  snd_pcm_writei → 44100 frames
```

### Client log

```text
336 errors: 0
playback_error_audio_driver: 0
AudioRendererImpl ... started driver playback
PlaybackStatus: Playing at t+2,4,6,8,10,12,14,16 s
```

---

## 20. Appendix D — File inventory

| Path | Purpose |
|---|---|
| `/usr/bin/spotify` | launcher symlink |
| `/usr/share/spotify/spotify` | ELF binary (links `libasound`) |
| `/usr/share/spotify/libcef.so` | Chromium Embedded Framework |
| `/usr/share/spotify/Apps/xpui.spa` | main UI bundle |
| `/usr/share/spotify/Apps/login.spa` | login UI bundle (proxy code/i18n) |
| `~/.config/spotify/prefs` | native prefs incl. `network.proxy.*` |
| `~/.config/spotify/Users/<account>-user/` | persisted session |
| `~/.cache/spotify/` | CEF cache/storage/crashpad |
| `~/.asoundrc` | ALSA default → WSLg Pulse |
| `~/.asoundrc.bak.*` | previous audio config backups |
| `~/.local/share/applications/spotify.desktop` | desktop launcher |
| `~/.local/share/applications/fakebrowser.desktop` | login capture handler (optional) |
| `~/.config/mimeapps.list` | URL scheme defaults |
| `/etc/apt/sources.list.d/spotify.list` | Spotify repo |
| `/etc/apt/trusted.gpg.d/spotify.gpg` | signing key (deployed) |
| `/etc/apt/keyrings/spotify.gpg` | recommended modern location (if used) |
| `/etc/apt/apt.conf.d/95proxies`, `95proxy` | APT proxy |
| `/mnt/wslg/PulseServer` | WSLg PulseAudio socket |
| `/tmp/opencode/*.log` | ephemeral debug logs |

Desktop launcher (deployed):

```ini
[Desktop Entry]
Type=Application
Name=Spotify
GenericName=Music Player
Icon=/usr/share/spotify/icons/spotify-linux-128.png
TryExec=spotify
Exec=spotify %U
Terminal=false
MimeType=x-scheme-handler/spotify;
Categories=Audio;Music;Player;AudioVideo;
StartupWMClass=spotify
```

---

## 21. Appendix E — Glossary

| Term | Meaning |
|---|---|
| **AP (access point)** | Spotify server endpoint for its proprietary raw-TCP protocol |
| **CEF** | Chromium Embedded Framework; renders Spotify's UI |
| **DPoP** | Demonstrating Proof of Possession; binds OAuth tokens to a key |
| **PKCE** | Proof Key for Code Exchange; protects the OAuth code flow |
| **`flow_ctx`** | Time-limited context tying an OAuth flow to the client |
| **Squid** | The corporate HTTP proxy (CONNECT tunneling) |
| **WSLg** | Windows Subsystem for Linux GUI (X/Wayland + PulseAudio) |
| **RDPSink** | WSLg's Pulse sink that forwards audio to Windows |
| **ALSA** | Linux sound API Spotify links against |
| **NSS** | Chromium's certificate database on Linux |
| **MPRIS** | D-Bus media-player control interface |

---

## 22. Appendix F — References

- Chromium `net_error_list.h` (`-336 ERR_NO_SUPPORTED_PROXIES`):
  <https://github.com/chromium/chromium/blob/main/net/base/net_error_list.h>
- Spotify Community — "Can't solve the error session:103":
  <https://community.spotify.com/t5/Desktop-Windows/Can-t-solve-the-error-session-103/td-p/7406353>
- Arch Linux Forums — Spotify network error (`accounts:4` / `session:103`):
  <https://bbs.archlinux.org/viewtopic.php?id=314401>
- CachyOS Forum — Session 103 fix (Flatpak):
  <https://discuss.cachyos.org/t/solucion-error-session-103-de-spotify-en-cachyos-flatpak/31593>
- Spotify Community — ongoing desktop login issues:
  <https://community.spotify.com/t5/Ongoing-Issues/Downtime-June-16th-Spotify-not-loading-or-showing-error-messages/idi-p/7472422>

> Community reports are context, not authority. In this environment `session:103`
> had a concrete local cause (`-336`). Always rule out `-336` first.

---

*End of field notes.*
