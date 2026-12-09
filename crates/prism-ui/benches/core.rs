//! Hot-path benchmarks: token resolution (runs on every theme change),
//! material resolution and motion sampling (run per surface / per frame).
use criterion::{Criterion, criterion_group, criterion_main};
use prism_ui::materials::{Material, MaterialContext, Placement, SurfaceRole, resolve};
use prism_ui::motion::{Animated, MotionRole, MotionScheme, Spring};
use prism_ui::platform::Capabilities;
use prism_ui::tokens::{Appearance, ThemeConfig, Tokens, VisualLanguage};
use std::hint::black_box;
use std::time::{Duration, Instant};

fn tokens(c: &mut Criterion) {
    let mut g = c.benchmark_group("tokens");
    for language in VisualLanguage::ALL {
        let config = ThemeConfig::new(language, Appearance::Dark);
        g.bench_function(format!("resolve/{}", language.slug()), |b| {
            b.iter(|| Tokens::resolve(black_box(&config)))
        });
    }
    g.finish();
}

fn materials(c: &mut Criterion) {
    let caps = Capabilities::detect();
    let tokens = Tokens::resolve(&ThemeConfig::new(
        VisualLanguage::LiquidGlass,
        Appearance::Light,
    ));
    c.bench_function("materials/resolve", |b| {
        b.iter(|| {
            resolve(
                black_box(Material::Glass),
                SurfaceRole::Sidebar,
                Placement::Anchored,
                MaterialContext {
                    policy: Default::default(),
                    language: VisualLanguage::LiquidGlass,
                    colors: &tokens.colors,
                    caps: &caps,
                    tint: None,
                },
            )
        })
    });
}

fn motion(c: &mut Criterion) {
    c.bench_function("motion/spring_value", |b| {
        b.iter(|| Spring::BOUNCY.value(black_box(0.237)))
    });
    let scheme = MotionScheme::new(VisualLanguage::MaterialExpressive, false);
    let transition = scheme.transition(MotionRole::StateChange);
    let start = Instant::now();
    let mut animated = Animated::new(0.0);
    animated.animate_to(1.0, transition, start);
    let now = start + Duration::from_millis(120);
    c.bench_function("motion/animated_value", |b| {
        b.iter(|| animated.value(black_box(now)))
    });
}

criterion_group!(benches, tokens, materials, motion);
criterion_main!(benches);
