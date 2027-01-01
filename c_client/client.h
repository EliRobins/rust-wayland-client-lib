#ifndef CLIENT_H_
#define CLIENT_H_

#include <stdint.h>
#include <stdbool.h>
#include <stdlib.h>
#include <wayland-client.h>

// The client_state struct is defined in the client.c file
struct client_state;
typedef struct client_state ClientState;

// Initialize the client
ClientState *init_client(uint32_t width, uint32_t height, void *user_data, const void *pixel_renderer, const void *config_data);

// Returns the number of dispatched events on sucess or -1 on failure. This is blocking
int display_dispatch(ClientState *client_state);

void *create_region(ClientState *client_state);
void destroy_region(void *wl_region);
void add_region(void *wl_region, uint32_t x, uint32_t y, uint32_t width, uint32_t height);
void subtract_region(void *wl_region, uint32_t x, uint32_t y, uint32_t width, uint32_t height);
void set_input_region(ClientState *client_state, void *wl_region);

// The function to get a layer surface
bool set_layer_surface(ClientState *client_state, uint32_t layer);
// The functions that work when the client has a layer surface
void layer_surface_set_size(ClientState *client_state, uint32_t width, uint32_t height);
void layer_surface_set_anchor(ClientState *client_state, uint32_t anchor);
void layer_surface_set_exclusive_zone(ClientState *client_state, int32_t exclusive_zone);
void layer_surface_set_margin(ClientState *client_state, uint32_t margin_top, uint32_t margin_right, uint32_t margin_bottom, uint32_t margin_left);
void layer_surface_set_keyboard_interactivity(ClientState *client_state, uint32_t interactivity);
void layer_surface_add_listener(ClientState *client_state);

// Basic getters
bool get_closed(const ClientState *client_state);
uint32_t get_last_frame(const ClientState *client_state);
uint32_t get_dt(const ClientState *client_state);
uint32_t get_width(const ClientState *client_state);
uint32_t get_height(const ClientState *client_state);
bool get_changed(const ClientState *client_state);

// Mark the client as having changed the display -- for optimization purposes
// This needs to be called any time the screen should be redrawn by `render_pixels`
void set_changed(ClientState *client_state, bool changed);

// Clean up all of the members of the client state by calling appropriate destructors
void destroy(ClientState *client_state);

// Not implemented in client.c
void render_pixels(uint32_t* pixels, uint32_t width, uint32_t height, void *data, const void *pixel_renderer);
void configure_surface(ClientState *client_state, const void *config_data);

#endif
