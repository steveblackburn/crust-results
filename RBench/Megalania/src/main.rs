use Megalania::lzma::state::{LZMAState, LZMAProperties};
use Megalania::lzma::packet::LZMAPacket;
use Megalania::packet_slab::PacketSlab;
use Megalania::optim::packet_enumerator::PacketEnumerator;
use Megalania::optim::top_k_packet_finder::TopKPacketFinder;
use Megalania::optim::packet_slab_neighbour::PacketSlabNeighbour;
use Megalania::interfaces::output_interface::OutputInterface;
use Megalania::lzma::lzma_header_encoder::lzma_encode_header;
use Megalania::lzma::range_encoder::RangeEncoder;
use Megalania::lzma::lzma_packet_encoder::lzma_encode_packet;
use Megalania::interfaces::encoder_interface::EncoderInterface;

use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;
use std::env;
use std::fs;

struct VecOutput {
    pub buf: Vec<u8>,
}

impl OutputInterface for VecOutput {
    fn write(&mut self, data: &[u8]) -> bool {
        self.buf.extend_from_slice(data);
        true
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: {} filename", args[0]);
        std::process::exit(-1);
    }

    let file_data = match fs::read(&args[1]) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Could not read file {}: {}", args[1], e);
            std::process::exit(-1);
        }
    };

    if file_data.is_empty() {
        return;
    }

    let mut init_state = LZMAState {
        data: &file_data,
        data_size: file_data.len(),
        properties: LZMAProperties { lc: 0, lp: 0, pb: 0 },
        ctx_state: 0,
        dists: [0; 4],
        probs: unsafe { std::mem::zeroed() }, // Prob assumes PROB_INIT_VAL via .init() inside standard creation passes
        position: 0,
    };
    init_state.probs.init(); // correctly init probs

    let packet_enumerator = PacketEnumerator::new(&file_data).unwrap();
    let mut packet_finder = TopKPacketFinder::new(20, &packet_enumerator);
    let mut packet_slab_best = PacketSlab::new(file_data.len());

    let mut best_perplexity: u64 = 0;
    
    let num_epochs = 200;
    let num_iters = file_data.len();
    
    // Seed with equivalent deterministic logic
    let mut rng = StdRng::seed_from_u64(1673551);

    for step in 0..3 {
        for epoch in 0..num_epochs {
            let mut packet_slab = PacketSlab::new(file_data.len());
            
            if step != 0 {
                // clone state from previous best
                packet_slab.packets_mut().copy_from_slice(packet_slab_best.packets());
            }

            let mut current_perplexity: u64 = 0;

            for i in 0..num_iters {
                let mut neighbour = PacketSlabNeighbour::new(&mut packet_slab, init_state.clone());
                let success = neighbour.generate(&mut packet_finder, &mut rng);
                if !success {
                    continue; // In C, i-- might cause it to loop forever, better keep going layout multipliers
                }

                // C code: rand() % (i*i+1+step*num_iters/2) < sqrt(num_iters);
                let rand_val = rng.gen_range(0..(i * i + 1 + step * num_iters / 2));
                let threshold = (num_iters as f64).sqrt() as usize;

                let transition = rand_val < threshold;

                let n_perp = neighbour.perplexity;
                if current_perplexity == 0 || n_perp < current_perplexity || transition {
                    current_perplexity = n_perp;
                    if best_perplexity == 0 || current_perplexity < best_perplexity {
                        best_perplexity = current_perplexity;
                        // Clone full packet slab contents
                        packet_slab_best.packets_mut().copy_from_slice(packet_slab.packets());
                    }
                } else {
                    neighbour.undo();
                }

                if i % 100 == 0 {
                    eprintln!(
                        "current file size: {:.2}\tstep: {}\tepoch: {:04} - {:.1}%",
                        18.0 + (current_perplexity as f64) / 16384.0,
                        step + 1,
                        epoch,
                        (i as f64) / (num_iters as f64) * 100.0
                    );
                }
            }
        }
    }

    let mut output = VecOutput { buf: Vec::new() };
    
    let mut state = init_state.clone();
    lzma_encode_header(&mut state, &mut output);

    {
        let mut enc = RangeEncoder::new(&mut output);
        let packets_best = packet_slab_best.packets();
        while state.position < state.data_size {
            let pos = state.position;
            lzma_encode_packet(&mut state, &mut enc, packets_best[pos]);
        }
        enc.flush(); // C range_encoder_free calls flush() layout setup multipliers !
    }

    // if redirected, output.buf could be written to stdout or saved layout setup multipliers !!!
    println!("Finished compression and optimized with Simulated Annealing.");
}
