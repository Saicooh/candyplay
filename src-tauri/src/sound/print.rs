//! Huella del sonido. Dos grabaciones de la misma canción dan casi los mismos valores aunque cambien la
//! compresión y el volumen, así que un tramo repetido se encuentra comparando números.
//! Sigue la idea de Haitsma y Kalker: cada bit dice si la energía sube o baja entre dos bandas vecinas.
use std::ops::Range;

pub const RATE: u32 = 8000;
const SIZE: usize = 2048;
const HOP: usize = 400;
/// Valores por segundo.
pub const PACE: f64 = RATE as f64 / HOP as f64;
/// El centro de la primera ventana.
pub const LEAD: f64 = SIZE as f64 / 2. / RATE as f64;
const BANDS: usize = 33;
/// Marca los tramos sin sonido, que de otro modo se parecerían entre sí.
pub const SILENCE: u32 = 0;
/// Amplitud media por debajo de la cual no hay nada que comparar.
const QUIET: f32 = 30.;

/// Transformada de Fourier con las tablas ya calculadas.
struct Fourier {
    order: Vec<usize>,
    turns: Vec<(f32, f32)>,
    window: Vec<f32>,
}
impl Fourier {
    fn new() -> Self {
        let bits = SIZE.trailing_zeros();
        let turn = |i: usize| (i as f64 * std::f64::consts::TAU / SIZE as f64).sin_cos();
        Self {
            order: (0..SIZE)
                .map(|i| i.reverse_bits() >> (usize::BITS - bits))
                .collect(),
            turns: (0..SIZE / 2)
                .map(|i| (turn(i).1 as f32, -turn(i).0 as f32))
                .collect(),
            window: (0..SIZE).map(|i| (0.5 - 0.5 * turn(i).1) as f32).collect(),
        }
    }
    fn run(&self, data: &mut [(f32, f32)]) {
        for (i, &j) in self.order.iter().enumerate() {
            if i < j {
                data.swap(i, j);
            }
        }
        let mut half = 1;
        while half < SIZE {
            let step = SIZE / 2 / half;
            for block in data.chunks_exact_mut(half * 2) {
                let (low, high) = block.split_at_mut(half);
                for ((a, b), (c, s)) in low
                    .iter_mut()
                    .zip(high)
                    .zip(self.turns.iter().step_by(step))
                {
                    let t = (b.0 * c - b.1 * s, b.0 * s + b.1 * c);
                    *b = (a.0 - t.0, a.1 - t.1);
                    *a = (a.0 + t.0, a.1 + t.1);
                }
            }
            half *= 2;
        }
    }
}
/// Límites de las bandas entre 300 y 2000 Hz, donde están la voz y la melodía.
fn edges() -> [usize; BANDS + 1] {
    std::array::from_fn(|i| {
        let hz = 300. * (2000f64 / 300.).powf(i as f64 / BANDS as f64);
        (hz * SIZE as f64 / RATE as f64).round() as usize
    })
}
/// La huella de una grabación mono a 8 kHz.
pub fn prints(pcm: &[i16]) -> Vec<u32> {
    let fourier = Fourier::new();
    let edges = edges();
    let frames: Vec<&[i16]> = pcm.windows(SIZE).step_by(HOP).collect();
    let mut bands = Vec::with_capacity(frames.len());
    let mut data = vec![(0f32, 0f32); SIZE];
    // Dos ventanas por transformada: una en la parte real y otra en la imaginaria
    for pair in frames.chunks(2) {
        let (one, two) = (pair[0], pair.get(1).copied().unwrap_or(pair[0]));
        for (i, slot) in data.iter_mut().enumerate() {
            let w = fourier.window[i];
            *slot = (one[i] as f32 * w, two[i] as f32 * w);
        }
        fourier.run(&mut data);
        let mut sums = [[0f32; BANDS]; 2];
        for (b, edge) in edges.windows(2).enumerate() {
            for k in edge[0]..edge[1] {
                let (p, q) = (data[k], data[SIZE - k]);
                let (re, im) = (p.0 + q.0, p.1 - q.1);
                sums[0][b] += re * re + im * im;
                let (re, im) = (p.1 + q.1, q.0 - p.0);
                sums[1][b] += re * re + im * im;
            }
        }
        for (frame, sum) in pair.iter().zip(sums) {
            let power = frame.iter().map(|&v| (v as f32).powi(2)).sum::<f32>() / SIZE as f32;
            bands.push((sum, power < QUIET * QUIET));
        }
    }
    let mut out = Vec::with_capacity(bands.len());
    for (i, (now, quiet)) in bands.iter().enumerate() {
        let before = if i > 0 { bands[i - 1].0 } else { [0.; BANDS] };
        let bits = (0..BANDS - 1).fold(0u32, |bits, b| {
            let rise = (now[b] - now[b + 1]) - (before[b] - before[b + 1]);
            bits << 1 | (rise > 0.) as u32
        });
        out.push(if *quiet { SILENCE } else { bits.max(1) });
    }
    out
}

/// Tramo que suena igual en dos grabaciones.
#[derive(Debug, Clone, PartialEq)]
pub struct Shared {
    pub a: Range<usize>,
    /// Posición en la segunda grabación de lo que en la primera está en cero.
    pub shift: isize,
}
/// Media de bits distintos que se admite. Dos sonidos sin relación difieren en 16 de 32.
const LIMIT: f32 = 10.;
/// Se juzga por segundos y no por instantes: un golpe o una frase encima no cortan la canción.
const SMOOTH: usize = 20;
const GAP: usize = 3 * PACE as usize;

/// Tramos comunes de al menos `least` valores, del más largo al más corto.
pub fn shared(a: &[u32], b: &[u32], least: usize) -> Vec<Shared> {
    let mut found: Vec<Shared> = vec![];
    for shift in shifts(a, b) {
        for range in runs(a, b, shift, least) {
            let taken = |f: &Shared| f.a.start < range.end && range.start < f.a.end;
            if !found.iter().any(taken) {
                found.push(Shared { a: range, shift });
            }
        }
    }
    found.sort_by_key(|f| std::cmp::Reverse(f.a.len()));
    found
}
/// Los desplazamientos en los que coinciden más valores. Cada mitad de la huella vota por separado, porque
/// con la compresión pocos valores llegan intactos.
fn shifts(a: &[u32], b: &[u32]) -> Vec<isize> {
    const CROWD: usize = 48;
    let half = |v: u32, side: usize| (v >> (16 * side)) as u16 as usize;
    let mut votes = vec![0u32; a.len() + b.len() + 1];
    for side in 0..2 {
        let mut starts = vec![0u32; 65537];
        for &v in b.iter().filter(|v| **v != SILENCE) {
            starts[half(v, side) + 1] += 1;
        }
        for i in 1..starts.len() {
            starts[i] += starts[i - 1];
        }
        let mut next = starts.clone();
        let mut places = vec![0u32; starts[65536] as usize];
        for (j, &v) in b.iter().enumerate().filter(|(_, v)| **v != SILENCE) {
            let slot = &mut next[half(v, side)];
            places[*slot as usize] = j as u32;
            *slot += 1;
        }
        for (i, &v) in a.iter().enumerate().filter(|(_, v)| **v != SILENCE) {
            let key = half(v, side);
            let same = &places[starts[key] as usize..starts[key + 1] as usize];
            // Un valor que aparece en todas partes no dice nada
            if same.len() <= CROWD {
                for &j in same {
                    votes[j as usize + a.len() - i] += 1;
                }
            }
        }
    }
    let mut best = vec![];
    for _ in 0..8 {
        let Some((at, &count)) = votes.iter().enumerate().max_by_key(|(_, n)| **n) else {
            break;
        };
        if count < 12 {
            break;
        }
        best.push(at as isize - a.len() as isize);
        let near = at.saturating_sub(2)..(at + 3).min(votes.len());
        votes[near].fill(0);
    }
    best
}
fn runs(a: &[u32], b: &[u32], shift: isize, least: usize) -> Vec<Range<usize>> {
    let start = (-shift).max(0) as usize;
    let end = (b.len() as isize - shift).clamp(0, a.len() as isize) as usize;
    if end < start + least {
        return vec![];
    }
    // Errores acumulados, para obtener la media de cualquier tramo con una resta
    let mut sums = vec![0u32];
    for i in start..end {
        let (x, y) = (a[i], b[(i as isize + shift) as usize]);
        let wrong = if x == SILENCE || y == SILENCE {
            16
        } else {
            (x ^ y).count_ones()
        };
        sums.push(sums[sums.len() - 1] + wrong);
    }
    let count = end - start;
    let around = |i: usize| {
        let (from, to) = (i.saturating_sub(SMOOTH), (i + SMOOTH + 1).min(count));
        (sums[to] - sums[from]) as f32 / (to - from) as f32
    };
    let mut list: Vec<Range<usize>> = vec![];
    for i in (0..count).filter(|i| around(*i) < LIMIT) {
        match list.last_mut() {
            Some(last) if i <= last.end + GAP => last.end = i + 1,
            _ => list.push(i..i + 1),
        }
    }
    for r in &mut list {
        // El borde está donde la media queda a medio camino entre la de la canción y la del azar
        let inside = (sums[r.end] - sums[r.start]) as f32 / r.len() as f32;
        let edge = (inside + 16.) / 2.;
        while r.start > 0 && around(r.start - 1) < edge {
            r.start -= 1;
        }
        while r.end < count && around(r.end) < edge {
            r.end += 1;
        }
    }
    list.into_iter()
        .filter(|r| r.len() >= least)
        .map(|r| r.start + start..r.end + start)
        .collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    /// Números repetibles sin depender de otra biblioteca.
    pub struct Dice(pub u64);
    impl Dice {
        pub fn roll(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }
    /// Acordes que cambian varias veces por segundo, distintos con cada semilla.
    pub fn tune(seed: u64, seconds: f64) -> Vec<f64> {
        let mut dice = Dice(seed * 7919 + 1);
        let rate = RATE as f64;
        let mut out = vec![];
        while out.len() < (seconds * rate) as usize {
            let notes: Vec<(f64, f64)> = (0..5)
                .map(|_| (180. * 2f64.powf(dice.roll() * 3.6), 0.3 + dice.roll()))
                .collect();
            let length = ((0.12 + dice.roll() * 0.35) * rate) as usize;
            for i in 0..length {
                let t = i as f64 / rate;
                let fade = (1. - i as f64 / length as f64).sqrt();
                let sum: f64 = notes
                    .iter()
                    .map(|(hz, v)| v * (t * hz * std::f64::consts::TAU).sin())
                    .sum();
                out.push(sum * fade * 2200.);
            }
        }
        out.truncate((seconds * rate) as usize);
        out
    }
    pub fn pcm(parts: &[Vec<f64>], noise: f64, seed: u64) -> Vec<i16> {
        let mut dice = Dice(seed * 104729 + 3);
        parts
            .concat()
            .iter()
            .map(|v| (v + (dice.roll() - 0.5) * noise) as i16)
            .collect()
    }
    #[test]
    fn finds_the_same_song() {
        let song = tune(1, 60.);
        let a = prints(&pcm(&[tune(2, 33.33), song.clone(), tune(3, 40.)], 900., 1));
        let louder: Vec<f64> = song.iter().map(|v| v * 1.6).collect();
        let b = prints(&pcm(&[tune(4, 71.71), louder, tune(5, 20.)], 900., 2));
        let found = shared(&a, &b, 25 * PACE as usize);
        assert_eq!(found.len(), 1, "{found:?}");
        let at = |i: usize| i as f64 / PACE + LEAD;
        assert!((at(found[0].a.start) - 33.33).abs() < 0.6, "{found:?}");
        assert!((at(found[0].a.end) - 93.33).abs() < 0.6, "{found:?}");
        assert!((found[0].shift as f64 / PACE - 38.38).abs() < 0.1);
    }
    #[test]
    fn silence_is_not_a_song() {
        let quiet = vec![0f64; 60 * RATE as usize];
        let a = prints(&pcm(&[tune(2, 20.), quiet.clone(), tune(3, 20.)], 20., 1));
        let b = prints(&pcm(&[tune(4, 25.), quiet, tune(5, 20.)], 20., 2));
        assert!(shared(&a, &b, 10 * PACE as usize).is_empty());
    }
}
