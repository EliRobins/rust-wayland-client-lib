#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub struct Color(u32);

impl Color {
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        let alpha_component = (alpha as u32) << 24;
        let red_component = (red as u32) << 16;
        let green_component = (green as u32) << 8;
        let blue_component = blue as u32;
        Self(alpha_component + red_component + green_component + blue_component)
    }

    #[must_use]
    pub const fn red(self) -> u8 {
        (self.0 >> 16) as u8
    }

    #[must_use]
    pub const fn green(self) -> u8 {
        (self.0 >> 8) as u8
    }

    #[must_use]
    pub const fn blue(self) -> u8 {
        self.0 as u8
    }

    #[must_use]
    pub const fn alpha(self) -> u8 {
        (self.0 >> 24) as u8
    }

    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    #[must_use]
    pub const fn lerp_components(x: Self, y: Self, (t_red, t_green, t_blue, t_alpha): (f32, f32, f32, f32)) -> Self {
        const fn lerp(x: u8, y: u8, t: f32) -> u8 {
            (x as f32 * (1.0 - t) + y as f32 * t) as u8
        }

        let lerped_red = lerp(x.red(), y.red(), t_red);
        let lerped_green = lerp(x.green(), y.green(), t_green);
        let lerped_blue = lerp(x.blue(), y.blue(), t_blue);
        let lerped_alpha = lerp(x.alpha(), y.alpha(), t_alpha);

        Self::new(lerped_red, lerped_green, lerped_blue, lerped_alpha)
    }

    #[must_use]
    pub const fn lerp(x: Self, y: Self, t: f32) -> Self {
        Self::lerp_components(x, y, (t, t, t, t))
    }
}


impl From<(u8, u8, u8, u8)> for Color {
    fn from((red, green, blue, alpha): (u8, u8, u8, u8)) -> Self {
        Self::new(red, green, blue, alpha)
    }
}

impl From<u32> for Color {
    fn from(value: u32) -> Self {
        Self(value)
    }
}
