//! The miner: every lane this computer can mine, for a pool or through the owner's own node.
#![forbid(unsafe_code)]
use frith_core::wallet::{Address, Short};
use frith_node::{
    cli,
    console::{self, Tone, lane_name},
    mining,
    work::{self, Setup},
};
use std::{
    collections::VecDeque,
    io::BufRead,
    path::PathBuf,
    process::ExitCode,
    sync::{Arc, Mutex},
    time::Duration,
};

const HELP: &str = "frith-miner: mines Frith (not independently audited)

Usage: frith-miner -o POOL -w ADDRESS [options]
       frith-miner --node -w ADDRESS [options]

  -w, --wallet ADDRESS   the address to pay, from your wallet; it starts with frith1. Without
                         it, the wallet of frith-wallet on this computer is paid
  -o, --pool POOL        mine for a shared or solo pool: ID@HOST:PORT, or its ID alone once
                         used; frith-sdk pools lists public ones
  -n, --node             mine without a pool, through frith-node running on this computer
      --node-dir DIR     the same, when that node was started with --datadir DIR

It uses the whole computer: every processor thread, shared between RandomX and Argon2id, and
every graphics card for Autolykos. To use less:

  -t, --threads N        processor threads; 0 leaves the processor alone
  -a, --lane LANES       only these: 0 RandomX, 1 Argon2id, 2 Autolykos, such as 02
      --no-gpu           leave the graphics cards alone
      --card NAME        only the card whose name contains NAME (repeatable)
      --list-cards       list the graphics cards and stop
      --intensity P      mine this share of the time, 10 to 100
      --max-temp C       slow down while the processor is hotter (Linux)
  -d, --datadir DIR      keep the miner's own files in DIR, such as for a second miner

To mine RandomX faster on Windows, run this once as administrator, then sign out and in:

      --large-pages      let your account keep the miner's memory in large pages

For pools:
      --max-fee PERCENT  the highest fee accepted, 3 by default
      --accept-terms     accept a pool's new payout scheme or fee recipient

While mining, type a key and press Enter: h speed, p pause, r resume, t temperature,
q quit. Pools are reached through Tor and do not see your internet address.";

#[derive(Debug, PartialEq)]
enum From {
    Pool(String),
    Node(PathBuf),
}
#[derive(Debug)]
struct Options {
    /// The address to pay, if given.
    wallet: Option<Address>,
    dir: PathBuf,
    from: From,
    /// Whether each lane may be mined.
    lanes: [bool; 3],
    threads: u16,
    /// Cards asked for by name; without any, all of them.
    cards: Vec<String>,
    max_ppm: u32,
    accept: bool,
    intensity: Option<u8>,
    max_temp: Option<f64>,
    local: bool,
}

fn options(args: &[String], cores: u16) -> Result<Options, String> {
    let (mut from, mut dir) = (None, None);
    let mut o = Options {
        wallet: None,
        dir: PathBuf::new(),
        from: From::Pool(String::new()),
        lanes: [true; 3],
        threads: cores,
        cards: vec![],
        max_ppm: 30_000,
        accept: false,
        intensity: None,
        max_temp: None,
        local: false,
    };
    let mut it = args.iter();
    let mut no_gpu = false;
    while let Some(a) = it.next() {
        let mut value = |what: &str| it.next().cloned().ok_or(format!("{a} needs {what}"));
        let source = match a.as_str() {
            "-o" | "--pool" => Some(From::Pool(value("a pool")?)),
            "-n" | "--node" => Some(From::Node(cli::node_dir())),
            "--node-dir" => Some(From::Node(value("a directory")?.into())),
            _ => None,
        };
        if source.is_some() {
            if std::mem::replace(&mut from, source).is_some() {
                return Err("choose one pool, or your own node".into());
            }
            continue;
        }
        match a.as_str() {
            "-w" | "--wallet" => o.wallet = Some(payee(&value("an address")?)?),
            "-d" | "--datadir" => dir = Some(value("a directory")?.into()),
            "-a" | "--lane" => {
                o.lanes = [false; 3];
                let lanes = value("lanes, such as 02")?;
                for c in lanes.bytes() {
                    let lane = o.lanes.get_mut(usize::from(c.wrapping_sub(b'0')));
                    *lane.ok_or("lanes are 0, 1 and 2")? = true;
                }
            }
            "-t" | "--threads" => {
                let n = value("a number")?.parse().ok().filter(|n| *n <= 1024);
                o.threads = n.ok_or("--threads takes 0 to 1024")?;
            }
            "--no-gpu" => no_gpu = true,
            "--card" => o.cards.push(value("part of a card's name")?),
            "--max-fee" => {
                let p: f64 = value("a percentage")?
                    .parse()
                    .ok()
                    .filter(|p| (0.0..=100.0).contains(p))
                    .ok_or("--max-fee takes a percentage")?;
                o.max_ppm = (p * 10_000.0).round() as u32;
            }
            "--intensity" => {
                let p = cli::intensity(&value("a percentage")?);
                o.intensity = Some(p.map_err(|e| e.to_string())?);
            }
            "--max-temp" => {
                let c = cli::max_temp(&value("degrees Celsius")?);
                o.max_temp = Some(c.map_err(|e| e.to_string())?);
            }
            "--accept-terms" => o.accept = true,
            "--local" if cli::TEST_BUILD => o.local = true,
            other => return Err(format!("unknown option {other}")),
        }
    }
    o.from = from.ok_or("name a pool with -o, or mine through your own node with --node")?;
    o.dir = dir.unwrap_or_else(cli::miner_dir);
    // Wherever it stands: --lane sets all of them.
    o.lanes[2] &= !no_gpu;
    if !o.lanes[2] && !o.cards.is_empty() {
        return Err("--card is for lane 2, which is off".into());
    }
    Ok(o)
}

/// The address in `text`, if mining rewards sent there can be used.
fn payee(text: &str) -> Result<Address, String> {
    let exchange = "that is an exchange's address, and an exchange cannot tell whose mining \
                    rewards it gets; use an address of your own wallet";
    match text.parse::<Address>() {
        Ok(a) if a.exchange || a.reference.is_some() => Err(exchange.into()),
        Ok(a) => Ok(a),
        Err(_) => Err(match text.parse::<Short>() {
            Ok(_) => "that is a short address; use the long one, which starts with frith1",
            Err(_) => "that is not a complete address; copy it again from your wallet",
        }
        .into()),
    }
}
/// The address of the wallet that `frith-wallet` keeps on this computer.
fn own_wallet() -> Result<Address, String> {
    let file = cli::data_dir().join("address.txt");
    let text = std::fs::read_to_string(file);
    payee(&text.map_err(|_| "give the address to pay with -w; frith-wallet shows yours")?)
}
/// How many of `threads` mine each processor lane: half each when both are on.
fn share(threads: u16, lanes: [bool; 3]) -> [u16; 2] {
    match lanes {
        [true, true, _] => [threads.div_ceil(2), threads / 2],
        [true, false, _] => [threads, 0],
        [false, true, _] => [0, threads],
        _ => [0, 0],
    }
}

/// Opens the graphics cards to mine with. One that cannot be used is left out, unless it was
/// asked for by name.
fn cards(o: &Options) -> Result<Vec<mining::Card>, String> {
    // The local trial chain has a hash of its own, which cards do not compute.
    if !o.lanes[2] || o.local {
        return Ok(vec![]);
    }
    let named = !o.cards.is_empty();
    let names = match named {
        true => o.cards.clone(),
        false => frith_gpu::usable(),
    };
    let mut open = vec![];
    for name in names {
        match mining::card(&name) {
            Ok((card, name)) => {
                console::row(lane_name(mining::CARD_LANE), &name);
                open.push(card);
            }
            Err(e) if named => return Err(e),
            Err(e) => console::say(&console::paint(Tone::Ochre, &format!("Not used: {e}"))),
        }
    }
    Ok(open)
}

/// Hashes counted once a second in each lane, for the last 15 minutes.
type Samples = Arc<Mutex<VecDeque<[u64; 3]>>>;

fn speed(samples: &Samples) -> String {
    let s = samples.lock().expect("samples");
    let mut out = match mining::paused() {
        true => "paused".to_string(),
        false => "speed".to_string(),
    };
    for (name, secs) in [("10s", 10), ("60s", 60), ("15m", 900)] {
        let rates = match s.len().checked_sub(secs + 1) {
            Some(from) => work::rates(&s[from], &s[s.len() - 1], secs as f64),
            None => "not known yet".into(),
        };
        out += &format!("\n  {name}  {rates}");
    }
    out
}

fn keys(samples: Samples) {
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { return };
        console::typed();
        let answer = match line.trim() {
            "h" => speed(&samples),
            "p" => {
                mining::pause(true);
                "paused; r resumes".into()
            }
            "r" => {
                mining::pause(false);
                "resumed".into()
            }
            "t" => match mining::temperature() {
                Some(c) => format!("processor {c:.0} °C"),
                None => "this system does not report processor temperatures".into(),
            },
            "q" => {
                console::footer("");
                console::say("stopped");
                std::process::exit(0)
            }
            "" => continue,
            other => format!("unknown key {other}: h, p, r, t or q"),
        };
        console::say(&answer);
    }
}

/// Asks Windows to let this account use large pages.
#[cfg(windows)]
fn large_pages() -> ExitCode {
    match mining::large_pages::allow() {
        Ok(()) => println!("Large pages are allowed for this account. Sign out and in once."),
        Err(e) => {
            eprintln!("error: {e}; run this as administrator");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
#[cfg(not(windows))]
fn large_pages() -> ExitCode {
    println!("Nothing to do: this system gives large pages without a special right.");
    ExitCode::SUCCESS
}

async fn mine(o: Options) -> Result<(), String> {
    let wallet = match o.wallet.clone() {
        Some(a) => a,
        None => own_wallet()?,
    };
    cli::bring_network(&o.dir).map_err(|e| format!("{}: {e}", o.dir.display()))?;
    if let Some(p) = o.intensity {
        mining::set_intensity(p);
    }
    if let Some(c) = o.max_temp {
        mining::hold_temperature(c);
    }
    console::say(&format!(
        "{} {}",
        console::strong(Tone::Lichen, "Frith miner"),
        env!("CARGO_PKG_VERSION")
    ));
    match &o.from {
        From::Pool(pool) => {
            console::row("Pool", pool);
            console::row("Max fee", &cli::percent(o.max_ppm));
        }
        From::Node(dir) => console::row("Node", &dir.display().to_string()),
    }
    let text = wallet.to_string();
    console::row(
        "Wallet",
        &format!("{}...{}", &text[..16], &text[text.len() - 6..]),
    );
    let mut rigs = vec![];
    for (lane, threads) in (0u8..).zip(share(o.threads, o.lanes)) {
        if threads > 0 {
            mining::set_threads(lane, threads);
            let threads = match threads {
                1 => "1 processor thread".to_string(),
                n => format!("{n} processor threads"),
            };
            console::row(lane_name(lane), &threads);
            rigs.push((lane, None));
        }
    }
    #[cfg(windows)]
    if o.threads > 0 && o.lanes[0] && !mining::large_pages::allowed() {
        let tip = "RandomX is faster with large pages; see --large-pages in --help";
        console::say(&console::paint(Tone::Ochre, tip));
    }
    rigs.extend(cards(&o)?.into_iter().map(|c| (mining::CARD_LANE, Some(c))));
    if rigs.is_empty() {
        return Err("nothing left to mine with; --help lists the options".into());
    }
    console::row(
        "Keys",
        "h speed, p pause, r resume, t temperature, q quit (then Enter)",
    );
    let samples: Samples = Arc::default();
    let s = samples.clone();
    std::thread::spawn(move || {
        let mut tick = 0u64;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let mut q = s.lock().expect("samples");
            q.push_back(work::hashes());
            if q.len() > 901 {
                q.pop_front();
            }
            drop(q);
            tick += 1;
            if tick.is_multiple_of(60) && !console::live() {
                println!("{}", speed(&s));
            }
        }
    });
    std::thread::spawn(move || keys(samples));
    let setup = Setup {
        owner: wallet.owner,
        dir: o.dir,
        rigs,
        local: o.local,
    };
    let end = match o.from {
        From::Pool(pool) => work::for_pool(setup, &pool, o.max_ppm, o.accept).await,
        From::Node(dir) => work::for_node(setup, &dir).await,
    };
    end.map_err(|e| e.to_string())
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "help" | "--help" | "-h") {
        println!("{HELP}");
        return match args.is_empty() {
            true => ExitCode::FAILURE,
            false => ExitCode::SUCCESS,
        };
    }
    if args.iter().any(|a| a == "--large-pages") {
        return large_pages();
    }
    if args.iter().any(|a| a == "--list-cards") {
        let cards = frith_gpu::cards();
        if cards.is_empty() {
            println!("no graphics card found");
        }
        cards.iter().for_each(|c| println!("{c}"));
        return ExitCode::SUCCESS;
    }
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let o = match options(&args, cores.try_into().unwrap_or(1024)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}; frith-miner --help lists the options");
            return ExitCode::FAILURE;
        }
    };
    match mine(o).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            console::say(&console::paint(Tone::Brick, &format!("error: {e}")));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use frith_core::wallet::Secrets;

    fn given(args: &str) -> Result<Options, String> {
        let args: Vec<String> = args.split_whitespace().map(String::from).collect();
        options(&args, 16)
    }
    #[test]
    fn the_whole_computer_mines_unless_told_otherwise() {
        let o = given("-o POOL").unwrap();
        assert_eq!((o.lanes, o.threads), ([true; 3], 16));
        assert!(o.cards.is_empty() && o.intensity.is_none());
        assert_eq!(share(o.threads, o.lanes), [8, 8]);
        assert_eq!(share(15, [true, true, false]), [8, 7]);
        assert_eq!(share(1, [true; 3]), [1, 0]);

        let o = given("--node -t 4 --no-gpu").unwrap();
        assert_eq!((o.lanes, o.threads), ([true, true, false], 4));
        assert_eq!(o.from, From::Node(cli::node_dir()));
        for either in ["-n --no-gpu -a 02", "-n -a 02 --no-gpu"] {
            assert_eq!(given(either).unwrap().lanes, [true, false, false]);
        }
        let o = given("--node-dir n -a 1").unwrap();
        assert_eq!(share(o.threads, o.lanes), [0, 16]);
        assert_eq!(o.from, From::Node("n".into()));
        let o = given("-n -t 0 --card RTX").unwrap();
        assert_eq!(share(o.threads, o.lanes), [0, 0]);
        assert_eq!(o.cards, ["RTX"]);
    }
    #[test]
    fn a_typed_address_is_paid_if_its_wallet_can_use_the_reward() {
        let own = Secrets::generate().address().unwrap();
        let o = given(&format!("-o POOL -w {own}")).unwrap();
        assert_eq!(o.wallet, Some(own.clone()));
        assert_eq!(o.dir, cli::miner_dir());
        assert!(given("-o POOL").unwrap().wallet.is_none());

        let mut exchange = own.clone();
        exchange.exchange = true;
        let mut deposit = own.clone();
        deposit.reference = Some([7; 8]);
        for (text, why) in [
            (exchange.to_string(), "exchange"),
            (deposit.to_string(), "exchange"),
            (own.short().to_string(), "long one"),
            (own.to_string().replacen("frith1", "frith2", 1), "complete"),
            (own.to_string()[..900].to_string(), "complete"),
        ] {
            assert!(payee(&text).unwrap_err().contains(why), "{text}");
        }
    }
    #[test]
    fn a_miner_needs_one_source_of_work() {
        assert!(given("-t 4").unwrap_err().contains("--node"));
        assert!(given("-o POOL --node").is_err());
        for bad in [
            "-o",
            "-n -a 3",
            "-n -t x",
            "-n --no-gpu --card X",
            "-n --gpu",
        ] {
            assert!(given(bad).is_err(), "{bad}");
        }
    }
}
