use std::ffi;

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
#[repr(C)]
pub struct Margins {
    pub top: ffi::c_int,
    pub right: ffi::c_int,
    pub bottom: ffi::c_int,
    pub left: ffi::c_int,
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
#[repr(C)]
pub struct SurfaceConfig {
    pub width: ffi::c_int,
    pub height: ffi::c_int,
    pub title: *const ffi::c_char,
    pub anchor: u32,
    pub layer: u32,
    pub margins: Margins,
    pub interactivity: u32,
}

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
    pub fn init_client(config: *const SurfaceConfig, user_data: *mut ffi::c_void, pixel_renderer: *const ffi::c_void) -> OpaqueMut;
    pub fn display_dispatch(client_state: OpaqueMut) -> ffi::c_int;
    pub fn should_close(client_state: OpaqueConst) -> bool;
    pub fn set_size(client_state: OpaqueMut, width: u32, height: u32);
    pub fn get_last_frame_time(client_state: OpaqueConst) -> u32;
    pub fn get_dt(client_state: OpaqueConst) -> u32;
    pub fn get_width(client_state: OpaqueConst) -> ffi::c_int;
    pub fn get_height(client_state: OpaqueConst) -> ffi::c_int;
    pub fn destroy(client_state: OpaqueMut);
}

pub type PixelRendererBox = Box<dyn Fn(*mut u32, ffi::c_int, ffi::c_int, *mut ffi::c_void)+ 'static>;

#[unsafe(no_mangle)]
pub extern "C" fn render_pixels(pixels: *mut u32, width: ffi::c_int, height: ffi::c_int, data: *mut ffi::c_void, c_pixel_renderer: *const ffi::c_void) {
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
