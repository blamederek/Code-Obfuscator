#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub original_bytes: usize,
    pub obfuscated_bytes: usize,
    pub original_entropy: f64,
    pub obfuscated_entropy: f64,
    pub entropy_increase: f64,
}

pub fn compute(original: &str, obfuscated: &str) -> Metrics {
    let original_entropy = shannon_entropy(original.as_bytes());
    let obfuscated_entropy = shannon_entropy(obfuscated.as_bytes());
    Metrics {
        original_bytes: original.len(),
        obfuscated_bytes: obfuscated.len(),
        original_entropy,
        obfuscated_entropy,
        entropy_increase: obfuscated_entropy - original_entropy,
    }
}

pub fn shannon_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let mut counts = [0u64; 256];
    for byte in data {
        counts[*byte as usize] += 1;
    }
    let total = data.len() as f64;
    counts
        .iter()
        .filter(|&&count| count > 0)
        .map(|&count| {
            let probability = count as f64 / total;
            -probability * probability.log2()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_has_zero_entropy() {
        assert_eq!(shannon_entropy(b""), 0.0);
    }

    #[test]
    fn uniform_single_byte_has_zero_entropy() {
        assert_eq!(shannon_entropy(b"aaaaaaaa"), 0.0);
    }

    #[test]
    fn entropy_is_bounded_between_zero_and_eight_bits() {
        let value = shannon_entropy(b"the quick brown fox jumps over the lazy dog 0123456789!@#$%");
        assert!(value > 0.0);
        assert!(value <= 8.0);
    }

    #[test]
    fn compute_reports_accurate_byte_counts() {
        let metrics = compute("abc", "abcdef");
        assert_eq!(metrics.original_bytes, 3);
        assert_eq!(metrics.obfuscated_bytes, 6);
    }
}
