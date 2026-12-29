//! Reduce the CC BY 4.0 MAD2TC_R0_27m20 disk diagnostics (Salas et al.,
//! https://doi.org/10.5281/zenodo.14793884) into the cinematic envelope.
//! Run in the directory containing the unpacked postprocess.npz arrays.
use std::{
    fs,
    io::{self, Write},
};

const RADII: usize = 520;
const TIMES: usize = 1603;

// This is a reader for the five specific, little-endian C-order f32 arrays
// from that release, not a generic NPY deserializer.
fn array(name: &str, shape: &str, len: usize) -> Vec<f32> {
    let data = fs::read(format!("{name}.npy")).unwrap();
    assert!(data.starts_with(b"\x93NUMPY\x01\x00"));
    let start = 10 + usize::from(u16::from_le_bytes([data[8], data[9]]));
    let header = std::str::from_utf8(&data[10..start]).unwrap();
    assert!(header.contains("'descr': '<f4'") && header.contains("'fortran_order': False"));
    assert!(header.contains(shape));
    assert_eq!(data.len() - start, 4 * len);
    data[start..]
        .chunks_exact(4)
        .map(|x| f32::from_le_bytes(x.try_into().unwrap()))
        .collect()
}

fn main() -> io::Result<()> {
    let times = array("t", "(1603,)", TIMES);
    let r = array("r", "(520,)", RADII);
    let data =
        ["aveRho", "HoR", "T_e_disk", "aveBsq"].map(|key| array(key, "(1603, 520)", TIMES * RADII));
    let mut out = io::BufWriter::new(io::stdout().lock());
    // Normalize each quantity at each radius by its late-time level. The
    // angular fine structure and absolute color scale are not in these data.
    for i in TIMES - 13..TIMES {
        assert!(times[i] > times[i - 1]);
        out.write_all(&(times[i] - times[TIMES - 13]).to_le_bytes())?;
        for radius in [2., 4., 8., 16., 32., 64.] {
            let j = r.partition_point(|x| *x < radius);
            let weight = (radius - r[j - 1]) / (r[j] - r[j - 1]);
            for (values, (lo, hi)) in
                data.iter()
                    .zip([(0.55, 1.65), (0.8, 1.2), (0.92, 1.08), (0.65, 1.55)])
            {
                let sample = |t: usize| {
                    let k = t * RADII + j;
                    let value = values[k - 1] + (values[k] - values[k - 1]) * weight;
                    assert!(value.is_finite() && value > 0.0);
                    value
                };
                let mean = (TIMES - 512..TIMES).map(sample).map(f64::from).sum::<f64>() / 512.0;
                let multiplier = (sample(i) / mean as f32).clamp(lo, hi);
                out.write_all(&multiplier.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
