machine = c7i.4xlarge

### installing build tools

sudo apt update && sudo apt install -y build-essential pkg-config libssl-dev curl git
curl https://sh.rustup.rs -sSf | sh -s -- -y
source $HOME/.cargo/env


### building release 

cd solana_vanity_generator
RUSTFLAGS="-C target-cpu=native" cargo build --release


### run in background 

nohup ./target/release/solana_vanity_generator > vanity.log 2>&1 &

### check logs

tail -f vanity.log
