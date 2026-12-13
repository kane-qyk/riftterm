#pragma once
#include <stdint.h>

struct RiftRdpHost;
struct RiftRdpText { const uint16_t* data; uint32_t len; };
struct RiftRdpConfig {
    uint32_t size;
    uint32_t version;
    uintptr_t parent;
    uint64_t generation;
    RiftRdpText server, username, domain, password;
    uint32_t port, width, height, scale, color_depth;
    uint32_t nla, clipboard;
    uint32_t redirect_drives, redirect_printers, redirect_ports;
    uint32_t redirect_smartcards, redirect_microphone, redirect_webauthn;
    uint32_t audio_mode;
    uint32_t admin, reconnect, max_attempts, performance;
    /// `AuthenticationLevel`: 0 accepts without validating, 1 requires a
    /// trusted certificate, 2 prompts when validation fails.
    uint32_t certificate_policy;
    /// 1 = never show a system dialog (connection tests own no user).
    uint32_t unattended;
    /// `KeepAliveInterval` in milliseconds.
    uint32_t keepalive_ms;
};
struct RiftRdpEvent { uint64_t generation; uint32_t kind; int32_t code; uint32_t extended; };
struct RiftRdpRect { int32_t x, y, width, height; uint32_t scale; };
struct RiftRdpStatus {
    uint32_t size;
    uint32_t connected;
    uint32_t drawing_ready;
    uint32_t callbacks;
    uint32_t width, height, color_depth, cipher_strength;
    uint32_t surface_width, surface_height, surface_visible;
};
struct RiftRdpCapabilities { uint32_t size, flags; uint16_t version[128]; };

extern "C" {
int32_t nya_rdp_create(const RiftRdpConfig*, RiftRdpHost**, uint32_t*) noexcept;
int32_t nya_rdp_start(RiftRdpHost*) noexcept;
int32_t nya_rdp_viewport(RiftRdpHost*, const RiftRdpRect*, uint32_t) noexcept;
int32_t nya_rdp_reparent(RiftRdpHost*, uintptr_t) noexcept;
int32_t nya_rdp_resize(RiftRdpHost*, uint32_t, uint32_t, uint32_t) noexcept;
int32_t nya_rdp_reconnect(RiftRdpHost*, uint32_t, uint32_t) noexcept;
int32_t nya_rdp_smart_sizing(RiftRdpHost*, uint32_t) noexcept;
int32_t nya_rdp_focus(RiftRdpHost*, uint32_t) noexcept;
int32_t nya_rdp_poll(RiftRdpHost*, RiftRdpEvent*) noexcept;
int32_t nya_rdp_status(RiftRdpHost*, RiftRdpStatus*) noexcept;
int32_t nya_rdp_capabilities(RiftRdpHost*, RiftRdpCapabilities*) noexcept;
int32_t nya_rdp_request_close(RiftRdpHost*, uint32_t*) noexcept;
int32_t nya_rdp_destroy(RiftRdpHost**) noexcept;
}
