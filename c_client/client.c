#define _POSIX_C_SOURCE 200112L
#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>
#include <wayland-client.h>
#include <stdlib.h>
#include "../c_protocols/wlr-layer-shell-unstable-v1.h"

#include <stdio.h>
#include "client.h"

#define UNUSED(var) var __attribute__((unused))

// Shared memory support code (I have no idea what any of this does)
static void randname(char *buf) {
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    long r = ts.tv_nsec;
    for (int i = 0; i < 6; ++i) {
        buf[i] = 'A'+(r&15)+(r&16)*2;
        r >>= 5;
    }
}

static int create_shm_file(void) {
    int retries = 100;
    do {
        char name[] = "/wl_shm-XXXXXX";
        randname(name + sizeof(name) - 7);
        --retries;
        int fd = shm_open(name, O_RDWR | O_CREAT | O_EXCL, 0600);
        if (fd >= 0) {
            shm_unlink(name);
            return fd;
        }
    } while (retries > 0 && errno == EEXIST);
    return -1;
}

static int allocate_shm_file(size_t size) {
    int fd = create_shm_file();
    if (fd < 0) return -1;
    int ret;
    do {
        ret = ftruncate(fd, size);
    } while (ret < 0 && errno == EINTR);
    if (ret < 0) {
        close(fd);
        return -1;
    }
    return fd;
}

struct client_state {
    // Globals
    struct wl_display *wl_display;
    struct wl_registry *wl_registry;
    struct wl_shm *wl_shm;
    struct wl_compositor *wl_compositor;
    struct zwlr_layer_shell_v1 *zwlr_layer_shell_v1;
    // Objects
    struct wl_surface *wl_surface;
    struct zwlr_layer_surface_v1 *zwlr_layer_surface_v1;
    // Pixel renderer (this is a FnOnce(*mut u32, ffi::c_int, ffi::c_int, *mut ffi::c_void) in Rust)
    const void *pixel_renderer;
    // User-accessible state
    void *user_data;
    uint32_t last_frame;
    uint32_t dt;
    uint32_t width, height;
    bool changed;
    bool closed;
};

static void wl_buffer_release(void *UNUSED(data), struct wl_buffer *wl_buffer) {
    // Sent by the compositor when it's no longer using this buffer
    wl_buffer_destroy(wl_buffer);
}

static const struct wl_buffer_listener wl_buffer_listener = {
    .release = wl_buffer_release,
};

// Important function does important stuff
static struct wl_buffer *draw_frame(ClientState *client_state) {
    // Ensure that we don't later try to mmap with a size of zero
    if (client_state->width == 0) {
        return NULL;
    };

    uint32_t width = client_state->width, height = client_state->height;
    uint32_t stride = width * 4;
    size_t size = stride * height;

    int fd = allocate_shm_file(size);
    if (fd == -1) return NULL;

    uint32_t *data = mmap(NULL, size, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
    if (data == MAP_FAILED) {
        close(fd);
        return NULL;
    }

    struct wl_shm_pool *pool = wl_shm_create_pool(client_state->wl_shm, fd, size);
    struct wl_buffer *buffer = wl_shm_pool_create_buffer(pool, 0, width, height, stride, WL_SHM_FORMAT_ARGB8888);
    wl_shm_pool_destroy(pool);
    close(fd);

    // Checking to ensure that the user hasn't already reclaimed the
    // client_state->pixel_renderer from the discard_pixel_renderer function
    if (client_state->pixel_renderer != NULL) {
        // This is a user-defined function to fill in the pixels
        render_pixels(data, width, height, client_state->user_data, client_state->pixel_renderer);
    }

    munmap(data, size);
    wl_buffer_add_listener(buffer, &wl_buffer_listener, NULL);
    return buffer;
}

static void zwlr_layer_surface_v1_configure(
    void *data,
    struct zwlr_layer_surface_v1 *zwlr_layer_surface_v1,
    uint32_t serial,
    uint32_t width, uint32_t height
) {
    ClientState *client_state = data;

    zwlr_layer_surface_v1_ack_configure(zwlr_layer_surface_v1, serial);

    struct wl_buffer *buffer = NULL;
    if (client_state->changed || client_state->width != width || client_state->height != height) {
        buffer = draw_frame(client_state);
        if (buffer != NULL) {
            wl_surface_attach(client_state->wl_surface, buffer, 0, 0);
            client_state->changed = false;
        }
    }

    wl_surface_commit(client_state->wl_surface);

    if (buffer != NULL) {
        wl_buffer_destroy(buffer);
    }

    if (width == 0 || height == 0) {
        // Compositor is deferring to us, so we don't have to update our stored width or height
        return;
    }

    client_state->width = width;
    client_state->height = height;
}

static void zwlr_layer_surface_v1_closed(void *data, struct zwlr_layer_surface_v1 *UNUSED(zwlr_layer_surface_v1)) {
    ClientState *client_state = data;
    client_state->closed = true;
}

static const struct zwlr_layer_surface_v1_listener zwlr_layer_surface_v1_listener = {
    .configure = zwlr_layer_surface_v1_configure,
    .closed = zwlr_layer_surface_v1_closed,
};

static const struct wl_callback_listener wl_surface_frame_listener;

static void wl_surface_frame_done(
    void *data,
    struct wl_callback *cb,
    uint32_t time
) {
    // Destroy this callback
    wl_callback_destroy(cb);

    // Request another frame
    ClientState *client_state = data;
    cb = wl_surface_frame(client_state->wl_surface);
    wl_callback_add_listener(cb, &wl_surface_frame_listener, client_state);

    if (client_state->changed) {
        struct wl_buffer *buffer = draw_frame(client_state);
        if (buffer != NULL) {
            wl_surface_attach(client_state->wl_surface, buffer, 0, 0);
            wl_surface_damage_buffer(client_state->wl_surface, 0, 0, client_state->width, client_state->height);
        }
        client_state->changed = false;
    }

    wl_surface_commit(client_state->wl_surface);

    // Update the client's saved frame times
    client_state->dt = time - client_state->last_frame;
    client_state->last_frame = time;
}

static const struct wl_callback_listener wl_surface_frame_listener = {
    .done = wl_surface_frame_done,
};

// Registry stuff

static void registry_global(
    void *data,
    struct wl_registry *wl_registry,
    uint32_t name,
    const char *interface,
    uint32_t UNUSED(version)
) {
    ClientState *client_state = data;
    if (strcmp(interface, wl_shm_interface.name) == 0) {
        client_state->wl_shm = wl_registry_bind(wl_registry, name, &wl_shm_interface, 2);
    } else if (strcmp(interface, wl_compositor_interface.name) == 0) {
        client_state->wl_compositor = wl_registry_bind(wl_registry, name, &wl_compositor_interface, 6);
    } else if (strcmp(interface, zwlr_layer_shell_v1_interface.name) == 0) {
        client_state->zwlr_layer_shell_v1 = wl_registry_bind(wl_registry, name, &zwlr_layer_shell_v1_interface, 5);
    }
}

static void registry_global_remove(void *UNUSED(data), struct wl_registry *UNUSED(registry), uint32_t UNUSED(name)) {
    // Intentionally empty
    return;
}

static const struct wl_registry_listener wl_registry_listener = {
    .global = registry_global,
    .global_remove = registry_global_remove,
};

// Initialize the client state based on a SurfaceConfig
ClientState *init_client(uint32_t width, uint32_t height, void *user_data, const void *pixel_renderer, const void *config_data) {
    // Ensure all the bytes are initialized to zero
    ClientState *client_state = calloc(1, sizeof(ClientState));

    client_state->wl_display = wl_display_connect(NULL);
    client_state->wl_registry = wl_display_get_registry(client_state->wl_display);
    wl_registry_add_listener(client_state->wl_registry, &wl_registry_listener, client_state);
    wl_display_roundtrip(client_state->wl_display);

    client_state->wl_surface = wl_compositor_create_surface(client_state->wl_compositor);
    struct wl_region *empty_region = wl_compositor_create_region(client_state->wl_compositor);
    // Stop the display from absorbing mouse inputs (mouse passthrough)
    wl_surface_set_input_region(client_state->wl_surface, empty_region);
    wl_region_destroy(empty_region);

    // Set the client's dimensions to those specified by the config
    client_state->width = width, client_state->height = height;
    // Store a pointer to the user's data so that they can access whatever they need to draw the display
    client_state->user_data = user_data;
    // Store the pixel renderer
    client_state->pixel_renderer = pixel_renderer;
    // Set it to be changed initially
    client_state->changed = true;

    configure_surface(client_state, config_data);

    // This is probably important
    wl_surface_commit(client_state->wl_surface);

    // I think this does stuff (like drawing the display every frame)
    struct wl_callback *cb = wl_surface_frame(client_state->wl_surface);
    wl_callback_add_listener(cb, &wl_surface_frame_listener, client_state);

    return client_state;
}

int display_dispatch(ClientState *client_state) {
    // `wl_display_dispatch` returns the number of dispatched events on sucess or -1 on failure
    return wl_display_dispatch(client_state->wl_display);
}

void *create_region(ClientState *client_state) {
    return wl_compositor_create_region(client_state->wl_compositor);
}

void destroy_region(void *wl_region) {
    wl_region_destroy(wl_region);
}

void add_region(void *wl_region, uint32_t x, uint32_t y, uint32_t width, uint32_t height) {
    wl_region_add(wl_region, x, y, width, height);
}

void subtract_region(void *wl_region, uint32_t x, uint32_t y, uint32_t width, uint32_t height) {
    wl_region_subtract(wl_region, x, y, width, height);
}

void set_input_region(ClientState *client_state, void *wl_region) {
    wl_surface_set_input_region(client_state->wl_surface, wl_region);
}

bool set_layer_surface(ClientState *client_state, uint32_t layer) {
    if (client_state->zwlr_layer_surface_v1 == NULL) {
        client_state->zwlr_layer_surface_v1 = zwlr_layer_shell_v1_get_layer_surface(client_state->zwlr_layer_shell_v1, client_state->wl_surface, NULL, layer, "LAYER_SURFACE");
        return true;
    } else {
        return false;
    }
}

void layer_surface_set_size(ClientState *client_state, uint32_t width, uint32_t height) {
    client_state->width = width;
    client_state->height = height;
    zwlr_layer_surface_v1_set_size(client_state->zwlr_layer_surface_v1, width, height);
}

void layer_surface_set_anchor(ClientState *client_state, uint32_t anchor) {
    zwlr_layer_surface_v1_set_anchor(client_state->zwlr_layer_surface_v1, anchor);
}

void layer_surface_set_exclusive_zone(ClientState *client_state, int32_t exclusive_zone) {
    // Positive value is only meaninful in the anchor is an edge, and then
    // it represents the distance from the edge in surface-local coordinates
    // to consider exclusive.
    // Setting it to zero indicates that the surface would like to be moved
    // to avoid occluding surfaces with a positive exclusive zone.
    // Setting it to -1 indicates that the surface wouldn't like to be moved.
    zwlr_layer_surface_v1_set_exclusive_zone(client_state->zwlr_layer_surface_v1, exclusive_zone);
}

void layer_surface_set_margin(ClientState *client_state, uint32_t margin_top, uint32_t margin_right, uint32_t margin_bottom, uint32_t margin_left) {
    // Even though this technically takes iint32_t, I've decided the margins must be non-negative
    zwlr_layer_surface_v1_set_margin(client_state->zwlr_layer_surface_v1, (int32_t)margin_top, (int32_t)margin_right, (int32_t)margin_bottom, margin_left);
}

void layer_surface_set_keyboard_interactivity(ClientState *client_state, uint32_t interactivity) {
    zwlr_layer_surface_v1_set_keyboard_interactivity(client_state->zwlr_layer_surface_v1, interactivity);
}

// Attaches a listener to the layer surfaces for configure or closed events
void layer_surface_add_listener(ClientState *client_state) {
    zwlr_layer_surface_v1_add_listener(client_state->zwlr_layer_surface_v1, &zwlr_layer_surface_v1_listener, client_state);
}

bool get_closed(const ClientState *client_state) {
    return client_state->closed;
}

uint32_t get_last_frame(const ClientState *client_state) {
    return client_state->last_frame;
}

uint32_t get_dt(const ClientState *client_state) {
    return client_state->dt;
}

uint32_t get_width(const ClientState *client_state) {
    return client_state->width;
}

uint32_t get_height(const ClientState *client_state) {
    return client_state->height;
}

bool get_changed(const ClientState *client_state) {
    return client_state->changed;
}

void set_changed(ClientState *client_state, bool changed) {
    client_state->changed = changed;
}

void destroy(ClientState *client_state) {
    client_state->pixel_renderer = NULL;

    if (client_state->zwlr_layer_surface_v1 != NULL) {
        zwlr_layer_surface_v1_destroy(client_state->zwlr_layer_surface_v1);
        client_state->zwlr_layer_surface_v1 = NULL;
    }

    if (client_state->zwlr_layer_shell_v1 != NULL) {
        zwlr_layer_shell_v1_destroy(client_state->zwlr_layer_shell_v1);
        client_state->zwlr_layer_shell_v1 = NULL;
    }

    if (client_state->wl_surface != NULL) {
        wl_surface_destroy(client_state->wl_surface);
        client_state->wl_surface = NULL;
    }

    if (client_state->wl_compositor != NULL) {
        wl_compositor_release(client_state->wl_compositor);
        client_state->wl_compositor = NULL;
    }

    free(client_state);
}
