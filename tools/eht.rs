//! Reduce EHT 2019-D01-01, M87 day 101 high-band Stokes I. Input is the
//! upstream CSV on stdin. Output one representative UV point per occupied
//! 1/16 Gλ square per annulus, retaining the sum of amplitudes and row count.
use std::{
    collections::BTreeMap,
    io::{self, BufRead, Write},
};

#[derive(Default)]
struct Cell {
    count: usize,
    u: f64,
    v: f64,
    amp: f64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut lines = io::stdin().lock().lines();
    if lines.next().transpose()?.as_deref() != Some("#SRC:M87,DATE(MJD):57854,FREQ:229.0707GHz")
        || lines.next().transpose()?.as_deref()
            != Some("#time(UTC),T1,T2,U(lambda),V(lambda),Iamp(Jy),Iphase(d),Isigma(Jy)")
    {
        return Err("Expected April 11, 2017 M87 high-band EHT Stokes I CSV".into());
    }
    let mut cells = BTreeMap::<(u32, i32, i32), Cell>::new();
    let mut samples = 0;
    for line in lines {
        let line = line?;
        let mut fields = line.split(',').skip(3);
        let mut number = || {
            fields
                .next()
                .ok_or("Missing column")?
                .parse::<f64>()
                .map_err(|_| "Invalid number")
        };
        let (u, v, amp) = (number()? / 1e9, number()? / 1e9, number()?);
        if !u.is_finite() || !v.is_finite() || !amp.is_finite() || amp < 0.0 {
            return Err("Non-physical amplitude or baseline".into());
        }
        let key = (
            (u.hypot(v) * 4.) as u32,
            (u * 16.).floor() as i32,
            (v * 16.).floor() as i32,
        );
        let cell = cells.entry(key).or_default();
        cell.count += 1;
        cell.u += u;
        cell.v += v;
        cell.amp += amp;
        samples += 1;
    }
    if samples != 8058 {
        return Err("Incomplete input: expected 8058 rows".into());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "bin,u_glambda,v_glambda,amplitude_sum_jy,count")?;
    for ((bin, _, _), cell) in cells {
        let n = cell.count as f64;
        writeln!(
            out,
            "{bin},{:.9},{:.9},{:.9},{}",
            cell.u / n,
            cell.v / n,
            cell.amp,
            cell.count
        )?;
    }
    out.flush()?;
    Ok(())
}
