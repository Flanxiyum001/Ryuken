//! The wallpapers. Seven are pixel shaders; the dragon and the pond are drawn with shapes.
pub mod chain;
pub mod defs;
#[cfg(windows)]
mod koi;
#[cfg(windows)]
mod ryu;

#[cfg(windows)]
pub use live::*;

/// What a drawn scene sees each frame. Pointer and ripples are 0..1 from the top left.
#[cfg(windows)]
pub struct Input<'a> { pub w: f32, pub h: f32, pub t: f32, pub dt: f32, pub mx: f32, pub my: f32, pub colors: [u32; 5], pub params: [f32; 3], pub ripples: &'a [(f32, f32, f32)] }

#[cfg(windows)]
mod live {
    use super::{defs::Scene, koi::Koi, ryu::Ryu, Input};
    use crate::{gfx::*, state::State};
    use windows::core::Result;

    enum Art { Shader, Ryu(Ryu), Koi(Koi) }
    /// One running copy of a scene: its clock, the eased pointer, and whatever swims in it.
    pub struct Live { pub scene: &'static Scene, art: Art, t: f32, at: (f32, f32), to: (f32, f32), ripples: Vec<(f32, f32, f32)> }

    impl Live {
        pub fn new(scene: &'static Scene) -> Live {
            let art = match scene.id { "ryu" => Art::Ryu(Ryu::new()), "koi" => Art::Koi(Koi::new()), _ => Art::Shader };
            Live { scene, art, t: 40.0, at: (0.62, 0.42), to: (0.62, 0.42), ripples: vec![] }
        }
        pub fn is_shader(&self) -> bool { matches!(self.art, Art::Shader) }
        pub fn point(&mut self, x: f32, y: f32) { self.to = (x, y) }
        pub fn ripple(&mut self, x: f32, y: f32) { self.ripples.push((x, y, 0.0)) }
        pub fn draw(&mut self, g: &Gfx, t: &Target, s: &State, dt: f32) -> Result<()> {
            let (v, p) = (s.variant(self.scene), s.scene_params(self.scene));
            let speed = 0.15 + p[0] * 1.7;
            self.t += dt * speed;
            let ease = 1.0 - (-dt * 4.0).exp();
            self.at.0 += (self.to.0 - self.at.0) * ease;
            self.at.1 += (self.to.1 - self.at.1) * ease;
            for q in &mut self.ripples { q.2 += dt }
            self.ripples.retain(|q| q.2 < 4.0);
            if self.is_shader() {
                let mut f = Frame { r: [t.w as f32, t.h as f32], t: self.t, m: [self.at.0, 1.0 - self.at.1], p, ..Default::default() };
                for (o, c) in f.pal.iter_mut().zip(v.c) { let c = rgba(c, 1.0); *o = [c.r, c.g, c.b, 1.0] }
                return g.shade(self.scene.id, t, &f);
            }
            let input = Input { w: t.w as f32, h: t.h as f32, t: self.t, dt: dt * speed, mx: self.at.0, my: self.at.1, colors: v.c, params: p, ripples: &self.ripples };
            let art = &mut self.art;
            g.draw(t, None, |c| match art { Art::Ryu(x) => x.draw(c, &input), Art::Koi(x) => x.draw(c, &input), Art::Shader => {} })
        }
    }
}
