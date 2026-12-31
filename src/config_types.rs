pub mod layer_surface {
    #[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
    pub enum Anchor {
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
        TopBar,
        BottomBar,
        LeftBar,
        RightBar,
        All,
    }

    impl From<Anchor> for u32 {
        fn from(anchor: Anchor) -> Self {
            match anchor {
                Anchor::None        => 0b0000,
                Anchor::Top         => 0b0001,
                Anchor::Bottom      => 0b0010,
                Anchor::Left        => 0b0100,
                Anchor::Right       => 0b1000,
                Anchor::TopLeft     => 0b0101,
                Anchor::TopRight    => 0b1001,
                Anchor::BottomLeft  => 0b0110,
                Anchor::BottomRight => 0b0110,
                Anchor::TopBar      => 0b1101,
                Anchor::BottomBar   => 0b1110,
                Anchor::LeftBar     => 0b0111,
                Anchor::RightBar    => 0b1011,
                Anchor::All         => 0b1111,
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

    impl From<Margins> for (u32, u32, u32, u32) {
        fn from(margins: Margins) -> Self {
            (margins.top, margins.right, margins.bottom, margins.left)
        }
    }

    #[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
    pub enum ExclusiveZone {
        #[default]
        NoMove,
        Move,
        Distance(u32)
    }

    impl From<ExclusiveZone> for i32 {
        fn from(exclusive_zone: ExclusiveZone) -> Self {
            match exclusive_zone {
                ExclusiveZone::NoMove => -1,
                ExclusiveZone::Move => 0,
                ExclusiveZone::Distance(distance) => distance as i32,
            }
        }
    }
}

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
pub enum Role {
    LayerSurface,
}

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
pub enum RoleConfig {
    LayerSurface {
        anchor: layer_surface::Anchor,
        layer: layer_surface::Layer,
        margins: layer_surface::Margins,
        interactivity: layer_surface::Interactivity,
        exclusive_zone: layer_surface::ExclusiveZone,
    },
}

impl RoleConfig {
    #[must_use]
    pub fn as_role(&self) -> Role {
        match self {
            Self::LayerSurface { .. } => Role::LayerSurface,
        }
    }
}

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
pub struct SurfaceConfig {
    pub width: u32,
    pub height: u32,
    pub title: String, // TODO: add an actual use to this or remove it
    pub role_config: RoleConfig,
}
