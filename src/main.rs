use clap::Parser;
use rand::prelude::*;
use std::collections::HashMap;

struct NgramModel {
    n: usize,
    // a map of n-grams to their frequencies
    // for a 3-gram model, a gram (c1,c2,c3) will be stored as
    // count[vec[c1,c2]][c3] = count
    freq: HashMap<Vec<char>, HashMap<char, f64>>,
}

#[allow(dead_code)]
enum PredictMode {
    TopK(usize),
    Sampling,
    Greedy,
}

impl NgramModel {
    fn new(n: usize) -> Self {
        NgramModel {
            n,
            freq: HashMap::new(),
        }
    }

    fn train(&mut self, dataset: &Dataset) {
        let mut count = HashMap::new();
        for sample in &dataset.data {
            let chars = sample.chars().collect::<Vec<_>>();
            for window in chars.windows(self.n) {
                let prefix = &window[..self.n - 1];
                let next = window[self.n - 1];
                *count
                    .entry(prefix.to_vec())
                    .or_insert_with(HashMap::new)
                    .entry(next)
                    .or_insert(0) += 1;
            }
        }
        // finalize training, convert counts into frequencies
        for (prefix, next_map) in count.iter() {
            let total_count: usize = next_map.values().sum();
            let freq_map = self.freq.entry(prefix.clone()).or_insert_with(HashMap::new);
            for (next_char, &count) in next_map {
                freq_map.insert(next_char.clone(), count as f64 / total_count as f64);
            }
        }
    }

    fn logits(&self, prefix: &[char]) -> Option<&HashMap<char, f64>> {
        self.freq.get(prefix)
    }
}

struct Dataset {
    data: Vec<String>,
}

impl Dataset {
    fn new() -> Self {
        Self { data: Vec::new() }
    }
    fn add(&mut self, path: &str) {
        let content = std::fs::read_to_string(path).expect("Failed to read file");
        let data = content
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();
        self.data.extend(data);
    }
}

struct NGramCollection {
    models: Vec<NgramModel>,
}

impl NGramCollection {
    fn new(n: Vec<usize>) -> Self {
        Self {
            models: n.into_iter().map(|n| NgramModel::new(n)).collect(),
        }
    }

    fn train(&mut self, dataset: &Dataset) {
        for model in &mut self.models {
            model.train(dataset);
        }
    }

    fn predict(&self, prefix: &[char], mode: &PredictMode) -> Option<char> {
        // combine every logits from different n-gram models
        // and select the next char according to decoding mode
        let mut combined_logits: HashMap<char, f64> = HashMap::new();
        for model in &self.models {
            if let Some(logits) = model.logits(prefix) {
                for (ch, &prob) in logits {
                    *combined_logits.entry(*ch).or_insert(0.0) += prob;
                }
            }
        }
        if combined_logits.is_empty() {
            return None;
        }
        // normalize combined logits
        let total: f64 = combined_logits.values().sum();
        for prob in combined_logits.values_mut() {
            *prob = *prob / (total + 1e-6); // avoid division by zero
        }
        // select next char according to mode
        use PredictMode::*;
        let mut rng = rand::rng();
        match mode {
            Greedy => {
                if let Some(next_map) = Some(&combined_logits) {
                    let (&best_char, _) = next_map
                        .iter()
                        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
                        .unwrap();
                    Some(best_char)
                } else {
                    None
                }
            }
            Sampling => {
                if let Some(next_map) = Some(&combined_logits) {
                    let dist =
                        rand::distr::weighted::WeightedIndex::new(next_map.values().cloned())
                            .unwrap();
                    let choices: Vec<char> = next_map.keys().cloned().collect();
                    Some(choices[dist.sample(&mut rng)])
                } else {
                    None
                }
            }
            TopK(k) => {
                if let Some(next_map) = Some(&combined_logits) {
                    let mut sorted_chars: Vec<(&char, &f64)> = next_map.iter().collect();
                    sorted_chars.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap());
                    let top_k: Vec<(&char, &f64)> = sorted_chars.into_iter().take(*k).collect();
                    let dist = rand::distr::weighted::WeightedIndex::new(
                        top_k.iter().map(|&(_, &freq)| freq),
                    )
                    .unwrap();
                    let choices: Vec<char> = top_k.iter().map(|&(ch, _)| *ch).collect();
                    Some(choices[dist.sample(&mut rng)])
                } else {
                    None
                }
            }
        }
    }
}

#[derive(Parser, Debug)]
struct Cli {
    #[arg(
        short,
        long,
        default_value = "honglou.txt",
        help = "Path to the dataset file"
    )]
    dataset_path: String,
    #[arg(
        short,
        long,
        default_value_t = 4,
        help = "The max `n` in n-gram model, if `--multi` is false, use only n-gram model with this n, else use 1 to n"
    )]
    n: usize,
    #[arg(
        long,
        default_value_t = false,
        help = "If true, use multipl n-gram models (1 to n)"
    )]
    multi: bool,
    #[arg(
        short,
        long,
        default_value_t = 2048,
        help = "Max length of generated text"
    )]
    len: usize,
    #[arg(
        short,
        long,
        default_value = "李宮裁、王熙鳳二人",
        help = "Prefix for text generation"
    )]
    prefix: String,
    #[arg(
        short,
        long,
        default_value_t = 3,
        help = "The k in top-k decoding mode, used when decoding mode is topk"
    )]
    topk: usize,
    #[arg(
        short,
        long,
        default_value = "sampling",
        help = "Decoding mode: sampling, greedy, topk"
    )]
    mode: String,
}

fn main() {
    let cli = Cli::parse();

    let mut dataset = Dataset::new();
    dataset.add(&cli.dataset_path);

    let n = cli.n;
    let min = if cli.multi { 1 } else { n };
    let mut model = NGramCollection::new((min..=n).collect());
    model.train(&dataset);
    let prefix = cli.prefix.chars().collect::<Vec<_>>();
    let max_len = cli.len;
    let mut generated = prefix.clone();
    let mode = match cli.mode.as_str() {
        "sampling" => PredictMode::Sampling,
        "greedy" => PredictMode::Greedy,
        "topk" => PredictMode::TopK(cli.topk),
        _ => {
            eprintln!("Unknown decoding mode: {}", cli.mode);
            return;
        }
    };
    for _ in 0..max_len {
        if let Some(next_char) = model.predict(&generated[generated.len() - (n - 1)..], &mode) {
            generated.push(next_char);
        } else {
            break;
        }
    }
    let generated_string: String = generated.into_iter().collect();
    println!("{}", generated_string);
}
