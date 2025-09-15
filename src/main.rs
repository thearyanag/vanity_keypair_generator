use bs58;
use rayon::prelude::*;
use solana_sdk::signature::{Keypair, Signer};
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone)]
struct Vanity {
    pubkey: String,
    privkey_b58: String,
}

// Custom iterator to control the generation loop
struct ConditionalIter {
    found_atomic: Arc<AtomicBool>,
}

impl Iterator for ConditionalIter {
    type Item = (); // The item type doesn't matter, it's a signal for work

    fn next(&mut self) -> Option<Self::Item> {
        if self.found_atomic.load(Ordering::Relaxed) {
            None // Stop iteration - we found our keypair
        } else {
            Some(()) // More work potentially available
        }
    }
}

#[tokio::main]
async fn main() {
    let target_prefix = "SendA1";
    let target_prefix_lower = target_prefix.to_ascii_lowercase();
    let output_file = "vanity_keypair.txt";

    // 🧠 start parallel keypair gen using Rayon
    let counter = Arc::new(AtomicUsize::new(0));
    let found = Arc::new(AtomicBool::new(false));
    let start = Instant::now();

    println!("🔍 Searching for keypair with prefix: {}", target_prefix);

    // Create the conditional iterator
    let conditional_iter = ConditionalIter {
        found_atomic: found.clone(),
    };

    let result = conditional_iter
        .par_bridge()
        .find_map_any(|_| {
            // This check ensures tasks stop if target is met while they are queued/starting
            if found.load(Ordering::Relaxed) {
                return None;
            }

            let kp = Keypair::new();
            let pubkey = kp.pubkey().to_string();

            if pubkey.to_ascii_lowercase().starts_with(&target_prefix_lower) {
                found.store(true, Ordering::SeqCst);
                println!("🎯 Found! => {}", pubkey);

                let privkey_b58 = bs58::encode(kp.to_bytes()).into_string();
                return Some(Vanity {
                    pubkey,
                    privkey_b58,
                });
            }

            let c = counter.fetch_add(1, Ordering::Relaxed);
            if c % 100_000 == 0 {
                println!("Checked {} keypairs...", c);
            }
            
            None
        });

    if let Some(vanity_keypair) = result {
        // Save to file
        match save_to_file(&vanity_keypair, output_file) {
            Ok(_) => println!("✅ Keypair saved to {}", output_file),
            Err(e) => eprintln!("❌ Failed to save to file: {}", e),
        }
        
        println!("✨ Done in {:.2?}", start.elapsed());
        println!("📊 Checked {} total keypairs", counter.load(Ordering::Relaxed));
    } else {
        println!("❌ No keypair found (this shouldn't happen with the infinite iterator)");
    }
}

fn save_to_file(vanity: &Vanity, filename: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(filename)?;

    writeln!(file, "=== Vanity Keypair ===")?;
    writeln!(file, "Public Key:  {}", vanity.pubkey)?;
    writeln!(file, "Private Key: {}", vanity.privkey_b58)?;
    // writeln!(file, "Timestamp:   {}", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"))?;
    writeln!(file, "")?;

    Ok(())
}