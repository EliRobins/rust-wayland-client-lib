use std::ffi;

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct OpaqueConst {
    ptr: *const ffi::c_void,
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct OpaqueMut {
    ptr: *mut ffi::c_void,
}

impl OpaqueMut {
    pub fn as_const(self) -> OpaqueConst {
        self.into()
    }
}

impl From<OpaqueMut> for OpaqueConst {
    fn from(opaque_const: OpaqueMut) -> Self {
        Self {
            ptr: opaque_const.ptr.cast_const(),
        }
    }
}

unsafe extern "C" {
    pub fn init_client(width: u32, height: u32, user_data: *mut ffi::c_void, pixel_renderer: *const ffi::c_void, config_data: *const ffi::c_void) -> OpaqueMut;

    pub fn display_dispatch(client_state: OpaqueMut) -> ffi::c_int;

    pub fn create_region(client_state: OpaqueMut) -> *mut ffi::c_void;
    pub fn destroy_region(wl_region: *mut ffi::c_void);
    pub fn add_region(wl_region: *mut ffi::c_void, x: u32, y: u32, width: u32, height: u32);
    pub fn subtract_region(wl_region: *mut ffi::c_void, x: u32, y: u32, width: u32, height: u32);
    pub fn set_input_region(client_state: OpaqueMut, wl_region: *mut ffi::c_void);

    pub fn set_layer_surface(client_state: OpaqueMut, layer: u32);
    pub fn layer_surface_set_size(client_state: OpaqueMut, width: u32, height: u32);
    pub fn layer_surface_set_anchor(client_state: OpaqueMut, anchor: u32);
    pub fn layer_surface_set_exclusive_zone(client_state: OpaqueMut, exclusive_zone: ffi::c_int);
    pub fn layer_surface_set_margin(client_state: OpaqueMut, margin_top: u32, margin_right: u32, margin_bottom: u32, margin_left: u32);
    pub fn layer_surface_set_keyboard_interactivity(client_state: OpaqueMut, interactivity: u32);
    pub fn layer_surface_add_listener(client_state: OpaqueMut);

    pub fn get_closed(client_state: OpaqueConst) -> bool;
    pub fn get_last_frame_time(client_state: OpaqueConst) -> u32;
    pub fn get_dt(client_state: OpaqueConst) -> u32;
    pub fn get_width(client_state: OpaqueConst) -> u32;
    pub fn get_height(client_state: OpaqueConst) -> u32;
    pub fn get_changed(client_state: OpaqueConst) -> bool;

    pub fn set_changed(client_state: OpaqueMut, changed: bool);

    pub fn destroy(client_state: OpaqueMut);
}

pub type PixelRendererBox = Box<dyn Fn(*mut u32, u32, u32, *mut ffi::c_void)+ 'static>;

#[unsafe(no_mangle)]
pub extern "C" fn render_pixels(pixels: *mut u32, width: u32, height: u32, data: *mut ffi::c_void, c_pixel_renderer: *const ffi::c_void) {
    let pixel_renderer = unsafe {
        // Get the boxed pixel renderer back from the C void pointer
        // Casting to a mut pointer here is fine since we'll put it back afterwards
        Box::from_raw(c_pixel_renderer.cast_mut().cast::<PixelRendererBox>())
    };

    // Call the pixel renderer on the data passed in
    pixel_renderer(pixels, width, height, data);

    // Ensure that the pixel renderer doesn't get dropped at the end of this scope
    let _ = Box::into_raw(pixel_renderer);
}

#[unsafe(no_mangle)]
pub extern "C" fn configure_surface(client_state: OpaqueMut, config_data: *const ffi::c_void) {
    use crate::config_types::{SurfaceConfig, RoleConfig};

    let surface_config = unsafe {
        config_data.cast::<SurfaceConfig>().as_ref_unchecked()
    };

    let (c_width, c_height) = (surface_config.width, surface_config.height);

    surface_config.input_region.assign_to(client_state);

    match surface_config.role_config {
        RoleConfig::LayerSurface {
            anchor, layer, margins,
            interactivity, exclusive_zone,
        } => {
            let c_layer = u32::from(layer);
            let c_anchor = u32::from(anchor);
            let c_margins = <(u32, u32, u32, u32)>::from(margins);
            let c_interactivity = u32::from(interactivity);
            let c_exclusive_zone = i32::from(exclusive_zone);

            unsafe {
                // Set the role of the client's surface to a layer surface
                set_layer_surface(client_state, c_layer);
                // Set the size of the client's layer surface from a width and height
                layer_surface_set_size(client_state, c_width, c_height);
                // Set the anchor of the client's layer surface based on a bitmap
                layer_surface_set_anchor(client_state, c_anchor);
                // Set the exclusive zone of the client's layer surface
                // Positive values are meaningful if the anchor is an edge, in which
                // case it represents the distance from the edge to consider exclusive
                // Setting it to zero means the surface is fine being moved
                // Setting it to negative one means the surface would not appreciate
                // being moved
                layer_surface_set_exclusive_zone(client_state, c_exclusive_zone);
                // Set the margins to each side of the client's layer surface
                layer_surface_set_margin(client_state, c_margins.0, c_margins.1, c_margins.2, c_margins.3);
                // Set how the keyboard interacts with the client's layer surface
                layer_surface_set_keyboard_interactivity(client_state, c_interactivity);
                // Attaches the listener to the layer surface for configure or close events
                layer_surface_add_listener(client_state);
            }
        },
    }
}
