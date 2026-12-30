use crate::c_wrapper;

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub enum Anchor  {
    #[default]
    None,
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl From<Anchor> for u32 {
    fn from(anchor: Anchor) -> Self {
        match anchor {
            Anchor::Top         => 0b0001,
            Anchor::Bottom      => 0b0010,
            Anchor::Left        => 0b0100,
            Anchor::Right       => 0b1000,
            Anchor::TopLeft     => 0b0101,
            Anchor::TopRight    => 0b1001,
            Anchor::BottomLeft  => 0b0110,
            Anchor::BottomRight => 0b1010,
            Anchor::None        => 0b0000,
        }
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
pub enum Layer {
    Background,
    Bottom,
    Top,
    Overlay,
}

impl From<Layer> for u32 {
    fn from(layer: Layer) -> Self {
        match layer {
            Layer::Background => 0,
            Layer::Bottom     => 1,
            Layer::Top        => 2,
            Layer::Overlay    => 3,
        }
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub enum Interactivity {
    #[default]
    None,
    Exclusive,
    OnDemand,
}

impl From<Interactivity> for u32 {
    fn from(interactivity: Interactivity) -> Self {
        match interactivity {
            Interactivity::None      => 0,
            Interactivity::Exclusive => 1,
            Interactivity::OnDemand  => 2,
        }
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub struct Margins {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

impl From<Margins> for c_wrapper::Margins {
    fn from(margins: Margins) -> Self {
        Self {
            top: margins.top as i32,
            right: margins.right as i32,
            bottom: margins.bottom as i32,
            left: margins.left as i32,
        }
    }
}

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
pub struct SurfaceConfig {
    pub width: u32,
    pub height: u32,
    pub title: String,
    pub anchor: Anchor,
    pub layer: Layer,
    pub margins: Margins,
    pub interactivity: Interactivity,
}

impl From<SurfaceConfig> for c_wrapper::SurfaceConfig {
    fn from(config: SurfaceConfig) -> Self {
        use std::ffi;

        Self {
            width: config.width as ffi::c_int,
            height: config.height as ffi::c_int,
            title: config.title.as_ptr().cast::<ffi::c_char>(),
            anchor: config.anchor.into(),
            layer: config.layer.into(),
            margins: config.margins.into(),
            interactivity: config.interactivity.into(),
        }
    }
}
