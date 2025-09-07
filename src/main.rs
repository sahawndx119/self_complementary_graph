//in the name of God

use petgraph::graph::UnGraph;
use petgraph::algo::is_isomorphic;
use std::process::{Command, Stdio};
use std::io::{BufRead, BufReader};
use std::error::Error;
use std::env;

fn parse_graph6(g6: &str) -> Result<Vec<Vec<u8>>, Box<dyn Error>> {
    let s = g6.trim();
    if s.is_empty() {
        return Err("empty graph6 string".into());
    }
    let bytes = s.as_bytes();
    let mut idx = 0usize;

    let first = bytes[0];
    if first < 63 {
        return Err("invalid graph6 header byte".into());
    }
    let n = (first - 63) as usize;
    idx += 1;

    let needed = n * (n - 1) / 2;
    let mut bits: Vec<u8> = Vec::with_capacity(needed);

    for &b in &bytes[idx..] {
        let val = (b as i32) - 63;
        if val < 0 || val > 63 {
            return Err("invalid graph6 data byte".into());
        }
        for k in (0..6).rev() {
            if bits.len() >= needed { break; }
            let bit = ((val >> k) & 1) as u8;
            bits.push(bit);
        }
        if bits.len() >= needed { break; }
    }
    if bits.len() < needed {
        return Err(format!("graph6 truncated: needed {} bits got {}", needed, bits.len()).into());
    }

    let mut adj = vec![vec![0u8; n]; n];
    let mut p = 0usize;
    for i in 0..n {
        for j in (i+1)..n {
            let b = bits[p];
            adj[i][j] = b;
            adj[j][i] = b;
            p += 1;
        }
    }
    Ok(adj)
}

fn adj_to_petgraph(adj: &Vec<Vec<u8>>) -> UnGraph<(), ()> {
    let n = adj.len();
    let mut g = UnGraph::<(), ()>::default();
    let nodes: Vec<_> = (0..n).map(|_| g.add_node(())).collect();
    for i in 0..n {
        for j in (i+1)..n {
            if adj[i][j] != 0 {
                g.add_edge(nodes[i], nodes[j], ());
            }
        }
    }
    g
}

fn complement_adj(adj: &Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let n = adj.len();
    let mut c = vec![vec![0u8; n]; n];
    for i in 0..n {
        for j in 0..n {
            if i == j {
                c[i][j] = 0;
            } else {
                c[i][j] = if adj[i][j] == 0 { 1 } else { 0 };
            }
        }
    }
    c
}

fn print_adj(adj: &Vec<Vec<u8>>) {
    for row in adj {
        let line: String = row.iter().map(|b| if *b == 1 { '1' } else { '0' }).collect();
        println!("{}", line);
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: cargo run -- <n>");
        return Ok(());
    }
    let n: usize = args[1].parse().map_err(|_| "n must be an integer")?;

    if !(n % 4 == 0 || n % 4 == 1) {
        println!("No self-complementary graphs exist for n = {} (n ≡ 2 or 3 (mod 4)).", n);
        return Ok(());
    }

    let mut child = Command::new("geng")
        .args([ "-q", &n.to_string() ])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to spawn geng: {}", e))?;

    let stdout = child.stdout.take().ok_or("failed to capture geng stdout")?;
    let reader = BufReader::new(stdout);

    let mut sc_count = 0usize;
    println!("Searching self-complementary graphs for n = {} ...", n);

    for line_res in reader.lines() {
        let line = line_res?;
        if line.trim().is_empty() { continue; }
        let adj = parse_graph6(&line)?;
        let g = adj_to_petgraph(&adj);
        let cadj = complement_adj(&adj);
        let gc = adj_to_petgraph(&cadj);
        if is_isomorphic(&g, &gc) {
            sc_count += 1;
            println!("\n--- Self-complementary graph #{} ---", sc_count);
            print_adj(&adj);
        }
    }

    let status = child.wait()?;
    if !status.success() {
        eprintln!("geng exited with non-zero status: {:?}", status);
    }

    println!("\nTotal self-complementary (non-isomorphic) graphs found for n = {} : {}", n, sc_count);
    Ok(())
}
