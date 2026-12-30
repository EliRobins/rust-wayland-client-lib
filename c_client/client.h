#ifndef CLIENT_H_
#define CLIENT_H_

#include <stdint.h>
#include <stdbool.h>
#include <stdlib.h>
#include <wayland-client.h>

// The client_state struct is defined in the client.c file
struct client_state;
typedef struct client_state ClientState;

typedef struct {
    uint32_t top;
    uint32_t right;
    uint32_t bottom;
    uint32_t left;
} Margins;

typedef struct {
    // Display width and height
    int width;
    int height;
    // This probably won't affect much, just how the WM might display it
    char *title;
    // Basically the location of the display onscreen, as a bitmap. Possible values: ZWLR_LAYER_SURFACE_V1_ANCHOR_(TOP, RIGHT, BOTTOM, LEFT)
    uint32_t anchor;
    // This controls the layer onscreen that the display should be displayed at. Possible values: ZWLR_LAYER_SHELL_V1_LAYER_(BACKGROUND, BOTTOM, TOP, OVERLAY)
    uint32_t layer;
    // This sets the margins to the sides of the screen. Only the margins relevant to the anchor will be used
    Margins margins;
    // This controls how the keyboard interacts with the display. Possible values: ZWLR_LAYER_SURFACE_V1_KEYBOARD_INTERACTIVITY_(NONE, EXCLUSIVE, ON_DEMAND)
    uint32_t interactivity;
} SurfaceConfig;

// Initialize the client
ClientState *init_client(SurfaceConfig *config, uint32_t width, uint32_t height, void *user_data, const void *pixel_renderer);

// Returns the number of dispatched events on sucess or -1 on failure. This is blocking
int display_dispatch(ClientState *client_state);

// The functions that work when the client has a layer surface
void layer_surface_set_size(ClientState *client_state, uint32_t width, uint32_t height);
void layer_surface_set_anchor(ClientState *client_state, uint32_t anchor);
void layer_surface_set_exclusive_zone(ClientState *client_state, int32_t exclusive_zone);
void layer_surface_set_margin(ClientState *client_state, uint32_t margin_top, uint32_t margin_right, uint32_t margin_bottom, uint32_t margin_left);
void layer_surface_set_keyboard_interactivity(ClientState *client_state, uint32_t interactivity);
void layer_surface_add_listener(ClientState *client_state);

// Basic getters
bool should_close(const ClientState *client_state);
uint32_t get_last_frame(const ClientState *client_state);
uint32_t get_dt(const ClientState *client_state);
uint32_t get_width(const ClientState *client_state);
uint32_t get_height(const ClientState *client_state);

// Clean up all of the members of the client state by calling appropriate destructors
void destroy(ClientState *client_state);

// Not implemented in client.c
void render_pixels(uint32_t* pixels, uint32_t width, uint32_t height, void *data, const void *pixel_renderer);
void configure_surface(ClientState *client_state);

#endif
