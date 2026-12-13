//! How long frames take: in the window every second with `--trace`, and with `--frames` a mission
//! drawn for so many seconds with no window and no screen to wait for.

use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use parkan_render::{CAPTURE_FORMAT, Gpu, Renderer};
use winit::event::WindowEvent;

use crate::health::Health;
use crate::window::Desk;
use crate::{App, Args, Running};

/// A frame in the window: from the one before it, and less what it waited for the screen.
#[derive(Default)]
pub struct Meter {
    /// When the last frame began, and the first of this second.
    last: Option<Instant>,
    since: Option<Instant>,
    apart: Times,
    work: Times,
}

impl Meter {
    /// A frame that began at `began` is over, having `waited` for the screen; each second, what
    /// its frames came to.
    pub fn frame(&mut self, began: Instant, waited: Duration) -> Option<String> {
        self.work.add(began.elapsed().saturating_sub(waited));
        if let Some(last) = self.last.replace(began) {
            self.apart.add(began - last);
        }
        let since = *self.since.get_or_insert(began);
        if began - since < Duration::from_secs(1) {
            return None;
        }
        self.since = Some(began);
        let (apart, work) = (std::mem::take(&mut self.apart), std::mem::take(&mut self.work));
        Some(format!("frames: {}, {apart} apart; {work} at work", apart.0.len()))
    }
}

/// How long each of some frames took, in ms.
#[derive(Default)]
struct Times(Vec<f64>);

impl Times {
    fn add(&mut self, time: Duration) {
        self.0.push(time.as_secs_f64() * 1000.0);
    }

    /// The time that `share` of them are done in.
    fn within(&self, share: f64) -> f64 {
        let mut sorted = self.0.clone();
        sorted.sort_by(f64::total_cmp);
        let rank = (share * sorted.len() as f64).ceil() as usize;
        sorted.get(rank.max(1) - 1).copied().unwrap_or(0.0)
    }
}

impl std::fmt::Display for Times {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let [median, most, worst] = [0.5, 0.99, 1.0].map(|share| self.within(share));
        write!(f, "median {median:.1} ms, 99 in 100 within {most:.1}, worst {worst:.1}")
    }
}

impl Running {
    /// No window: a picture of `size` that nobody sees, and a renderer with nothing to draw yet.
    pub fn unseen(size: (u32, u32)) -> Result<Running> {
        let gpu = pollster::block_on(Gpu::headless())?;
        let format = CAPTURE_FORMAT;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.0.max(1),
            height: size.1.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 1,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![format.remove_srgb_suffix()],
        };
        let picture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("unseen"),
            size: wgpu::Extent3d { width: config.width, height: config.height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: config.usage,
            view_formats: &config.view_formats,
        });
        let renderer = Renderer::new(&gpu.device, format);
        let display =
            wgpu::TextureViewDescriptor { format: Some(renderer.display_format()), ..Default::default() };
        let picture = Some(picture.create_view(&display));
        let (health, desk, waited) = (Health::of(&gpu.device), Desk::none(size), Default::default());
        Ok(Running { window: None, surface: None, picture, config, gpu, renderer, health, desk, waited })
    }
}

/// What the first frames make once for all the rest: pipelines, and the textures' first use.
const SETTLING: Duration = Duration::from_secs(1);

/// The command line's mission, played and drawn as in the window for `seconds`, into a picture of
/// `--size`: how long its frames take, the processor's part and then the card's. A window has the
/// two at work at once, on one frame and the next, so there a frame takes the longer of them, or
/// what the screen's rate makes it wait.
pub fn measure(game: &Path, args: &Args, seconds: f64) -> Result<()> {
    let mut app = App::load(game, args, args.mission(), None, &mut |_| {})?;
    let mut running = Running::unseen(args.size)?;
    let card = running.gpu.adapter.get_info();
    let device = running.gpu.device.clone();
    running.renderer = app.renderer(&running.gpu, running.config.format);
    app.open_hud(&mut running.renderer, &running.gpu)?;
    app.enter(running);
    let (mut whole, mut work, mut drawing) = (Times::default(), Times::default(), Times::default());
    let begun = Instant::now();
    while begun.elapsed() < SETTLING + Duration::from_secs_f64(seconds) {
        let began = Instant::now();
        app.window_event(WindowEvent::RedrawRequested);
        let worked = began.elapsed();
        device.poll(wgpu::PollType::wait_indefinitely()).context("the card has gone")?;
        let done = began.elapsed();
        if began - begun >= SETTLING {
            whole.add(done);
            work.add(worked);
            drawing.add(done - worked);
        }
    }
    if let Some(e) = app.running.as_ref().and_then(|r| r.health.over()) {
        return Err(e);
    }
    let (width, height) = args.size;
    println!("{}, {:?}, {width}x{height}: {} frames in {seconds} s", card.name, card.backend, whole.0.len());
    println!("  a frame        {whole}");
    println!("  the processor  {work}");
    println!("  then the card  {drawing}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn times(ms: impl IntoIterator<Item = u64>) -> Times {
        let mut times = Times::default();
        ms.into_iter().for_each(|ms| times.add(Duration::from_millis(ms)));
        times
    }

    #[test]
    fn the_median_and_the_worst_are_of_the_frames_in_any_order() {
        let some = times([9, 1, 5, 3, 30]);
        assert_eq!((some.within(0.5), some.within(1.0)), (5.0, 30.0));
        let many = times((1..=200).rev());
        assert_eq!((many.within(0.5), many.within(0.99), many.within(1.0)), (100.0, 198.0, 200.0));
        assert_eq!((times([7]).within(0.5), times([]).within(0.5)), (7.0, 0.0), "and of one, or of none");
    }

    #[test]
    fn the_windows_frames_are_told_once_a_second() {
        let mut meter = Meter::default();
        let began = Instant::now();
        let mut told = Vec::new();
        for n in 0..=20 {
            told.extend(meter.frame(began + Duration::from_millis(100 * n), Duration::ZERO));
        }
        assert_eq!(told.len(), 2);
        assert!(told.iter().all(|t| t.starts_with("frames: 10, median 100.0 ms")), "{told:?}");
    }
}
