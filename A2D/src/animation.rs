//! Time-based sprite-sheet animation resources with retained texture snapshots.
use crate::images::{Table, TextureResource};

const ANIMATION_KIND: u8 = 10;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationFrame {
    pub source: [f32; 4],
    pub frame: usize,
    pub playing: bool,
    pub finished: bool,
}

#[derive(Debug, Clone)]
struct SpriteAnimation {
    texture: TextureResource,
    start: usize,
    columns: usize,
    frame_width: u32,
    frame_height: u32,
    frame_count: usize,
    fps: f64,
    looping: bool,
    reverse: bool,
    frame: usize,
    elapsed: f64,
    playing: bool,
    paused: bool,
    finished: bool,
}

#[derive(Debug, Default)]
pub(crate) struct AnimationStore {
    items: Table<SpriteAnimation>,
}

impl Default for Table<SpriteAnimation> {
    fn default() -> Self {
        Self::new(ANIMATION_KIND)
    }
}

impl AnimationStore {
    pub fn create(
        &mut self,
        texture: TextureResource,
        start_column: i64,
        start_row: i64,
        frame_width: i64,
        frame_height: i64,
        frame_count: i64,
        fps: f32,
        looping: bool,
        reverse: bool,
    ) -> Result<i64, String> {
        if start_column < 0 || start_row < 0 {
            return Err("animation start cell cannot be negative".into());
        }
        if frame_width <= 0 || frame_height <= 0 || frame_count <= 0 {
            return Err("animation frame dimensions and count must be positive".into());
        }
        if !fps.is_finite() || fps <= 0.0 || fps > 1000.0 {
            return Err("animation speed must be finite and between 0 and 1000 FPS".into());
        }
        let fw = frame_width as u32;
        let fh = frame_height as u32;
        let columns = texture.data.width / fw;
        let rows = texture.data.height / fh;
        if columns == 0
            || rows == 0
            || texture.data.width % fw != 0
            || texture.data.height % fh != 0
        {
            return Err(
                "animation frame dimensions must fit the texture as a complete grid".into(),
            );
        }
        let start_column = start_column as usize;
        let start_row = start_row as usize;
        if start_column >= columns as usize || start_row >= rows as usize {
            return Err("animation start cell is outside the texture grid".into());
        }
        let cells = columns as usize * rows as usize;
        let start = start_row * columns as usize + start_column;
        let count = frame_count as usize;
        if count > cells - start {
            return Err("animation frame sequence extends beyond the texture grid".into());
        }
        let id = self.items.insert(SpriteAnimation {
            texture,
            start,
            columns: columns as usize,
            frame_width: fw,
            frame_height: fh,
            frame_count: count,
            fps: fps as f64,
            looping,
            reverse,
            frame: if reverse { count - 1 } else { 0 },
            elapsed: 0.0,
            playing: true,
            paused: false,
            finished: false,
        });
        tracing::debug!(
            animation = id,
            frames = frame_count,
            fps,
            looping,
            reverse,
            "created sprite animation"
        );
        Ok(id)
    }

    pub fn destroy(&mut self, id: i64) -> Result<(), String> {
        self.items
            .remove(id)
            .map(|_| {
                tracing::debug!(animation = id, "destroyed sprite animation");
            })
            .ok_or_else(|| "invalid or stale SpriteAnimation handle".into())
    }

    fn get(&self, id: i64) -> Result<&SpriteAnimation, String> {
        self.items
            .get(id)
            .ok_or_else(|| "invalid or stale SpriteAnimation handle".into())
    }

    fn get_mut(&mut self, id: i64) -> Result<&mut SpriteAnimation, String> {
        self.items
            .get_mut(id)
            .ok_or_else(|| "invalid or stale SpriteAnimation handle".into())
    }

    pub fn frame(&self, id: i64) -> Result<AnimationFrame, String> {
        let a = self.get(id)?;
        let index = a.start + a.frame;
        let column = index % a.columns;
        let row = index / a.columns;
        Ok(AnimationFrame {
            source: [
                (column as u32 * a.frame_width) as f32,
                (row as u32 * a.frame_height) as f32,
                a.frame_width as f32,
                a.frame_height as f32,
            ],
            frame: a.frame,
            playing: a.playing && !a.paused,
            finished: a.finished,
        })
    }

    pub fn texture(&self, id: i64) -> Result<TextureResource, String> {
        Ok(self.get(id)?.texture.clone())
    }

    pub fn play(&mut self, id: i64) -> Result<(), String> {
        let a = self.get_mut(id)?;
        if a.finished {
            a.frame = if a.reverse { a.frame_count - 1 } else { 0 };
            a.finished = false;
            a.elapsed = 0.0;
        }
        a.playing = true;
        a.paused = false;
        Ok(())
    }

    pub fn pause(&mut self, id: i64) -> Result<(), String> {
        let a = self.get_mut(id)?;
        if a.playing {
            a.paused = true;
        }
        Ok(())
    }

    pub fn resume(&mut self, id: i64) -> Result<(), String> {
        let a = self.get_mut(id)?;
        if a.playing {
            a.paused = false;
        }
        Ok(())
    }

    pub fn stop(&mut self, id: i64) -> Result<(), String> {
        let a = self.get_mut(id)?;
        a.playing = false;
        a.paused = false;
        a.finished = false;
        a.elapsed = 0.0;
        a.frame = if a.reverse { a.frame_count - 1 } else { 0 };
        Ok(())
    }

    pub fn restart(&mut self, id: i64) -> Result<(), String> {
        self.stop(id)?;
        self.play(id)
    }

    pub fn set_speed(&mut self, id: i64, fps: f32) -> Result<(), String> {
        if !fps.is_finite() || fps <= 0.0 || fps > 1000.0 {
            return Err("animation speed must be finite and between 0 and 1000 FPS".into());
        }
        self.get_mut(id)?.fps = fps as f64;
        Ok(())
    }

    pub fn set_looping(&mut self, id: i64, looping: bool) -> Result<(), String> {
        let a = self.get_mut(id)?;
        a.looping = looping;
        if looping && a.finished {
            a.finished = false;
            a.playing = true;
        }
        Ok(())
    }

    pub fn set_frame(&mut self, id: i64, frame: i64) -> Result<(), String> {
        let a = self.get_mut(id)?;
        if frame < 0 || frame as usize >= a.frame_count {
            return Err("animation frame is outside its configured sequence".into());
        }
        a.frame = frame as usize;
        a.elapsed = 0.0;
        a.finished = false;
        Ok(())
    }

    pub fn advance_frame(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(1.0) as f64;
        self.items.for_each_mut(|_, a| {
            if !a.playing || a.paused || a.finished {
                return;
            }
            let interval = 1.0 / a.fps;
            a.elapsed += dt;
            let steps = (a.elapsed / interval).floor() as usize;
            if steps == 0 {
                return;
            }
            a.elapsed -= steps as f64 * interval;
            if a.looping {
                let step = steps % a.frame_count;
                a.frame = if a.reverse {
                    (a.frame + a.frame_count - step) % a.frame_count
                } else {
                    (a.frame + step) % a.frame_count
                };
            } else if steps
                >= if a.reverse {
                    a.frame
                } else {
                    a.frame_count - 1 - a.frame
                }
            {
                a.frame = if a.reverse { 0 } else { a.frame_count - 1 };
                a.playing = false;
                a.finished = true;
                a.elapsed = 0.0;
            } else if a.reverse {
                a.frame -= steps;
            } else {
                a.frame += steps;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::images::{Filter, TextureData, Wrap};
    use std::sync::Arc;

    fn texture(w: u32, h: u32) -> TextureResource {
        TextureResource {
            data: Arc::new(TextureData {
                width: w,
                height: h,
                pixels: Arc::from(vec![255; (w * h * 4) as usize]),
                identity: 1,
                render_target: false,
            }),
            filter: Filter::Nearest,
            wrap: Wrap::Clamp,
            normal_map: None,
            lighting_enabled: true,
            emission: [0.; 4],
            ambient_factor: 1.,
            shadow_casting: false,
        }
    }

    #[test]
    fn grid_bounds_and_typed_handles_are_validated() {
        let mut s = AnimationStore::default();
        let id = s
            .create(texture(64, 32), 1, 0, 16, 16, 3, 10.0, true, false)
            .unwrap();
        assert_eq!(s.frame(id).unwrap().source, [16.0, 0.0, 16.0, 16.0]);
        assert!(
            s.create(texture(64, 32), 4, 0, 16, 16, 1, 10.0, true, false)
                .is_err()
        );
        assert!(
            s.create(texture(64, 32), 2, 1, 16, 16, 3, 10.0, true, false)
                .is_err()
        );
        assert!(
            s.create(texture(64, 32), 0, 0, 15, 16, 2, 10.0, true, false)
                .is_err()
        );
        assert!(s.set_frame(id, 3).is_err());
        s.destroy(id).unwrap();
        assert!(s.frame(id).is_err());
    }

    #[test]
    fn time_based_loop_reverse_pause_and_completion_work() {
        let mut s = AnimationStore::default();
        let looped = s
            .create(texture(64, 16), 0, 0, 16, 16, 4, 10.0, true, false)
            .unwrap();
        s.advance_frame(0.25);
        assert_eq!(s.frame(looped).unwrap().frame, 2);
        s.pause(looped).unwrap();
        s.advance_frame(1.0);
        assert_eq!(s.frame(looped).unwrap().frame, 2);
        s.resume(looped).unwrap();
        s.advance_frame(0.2);
        assert_eq!(s.frame(looped).unwrap().frame, 0);

        let reverse = s
            .create(texture(64, 16), 0, 0, 16, 16, 4, 10.0, false, true)
            .unwrap();
        s.advance_frame(0.3);
        assert_eq!(s.frame(reverse).unwrap().frame, 0);
        assert!(s.frame(reverse).unwrap().finished);
        s.play(reverse).unwrap();
        assert!(s.frame(reverse).unwrap().playing);
        assert_eq!(s.frame(reverse).unwrap().frame, 3);
        s.set_speed(reverse, 0.0).unwrap_err();
    }

    #[test]
    fn animation_retains_texture_snapshot_after_source_unload() {
        let mut source = Table::new(1);
        let texture_id = source.insert(texture(32, 16));
        let texture = source.get(texture_id).unwrap().clone();
        let mut s = AnimationStore::default();
        let id = s
            .create(texture, 0, 0, 16, 16, 2, 6.0, true, false)
            .unwrap();
        source.remove(texture_id).unwrap();
        assert_eq!(s.texture(id).unwrap().data.width, 32);
    }
}
