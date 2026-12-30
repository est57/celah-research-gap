//! A rough cost of reading an article or a set of abstracts, shown before anything is sent. List prices in US
//! dollars per million tokens, checked in December 2026 on the providers' own pages; the
//! window names that month, so change both together.

use crate::ai::Provider;

/// Instructions and answer format sent along with every article.
const FIXED_TOKENS: f64 = 1200.0;
/// The answer with its quotes, and the reasoning billed as output.
const ANSWER_TOKENS: f64 = 4000.0;
/// English prose has about four characters a token; tables and numbers have fewer.
const CHARS_PER_TOKEN: f64 = 3.5;

/// (model, input, output). DeepSeek's are its peak-hour prices, the higher ones.
fn price(p: Provider) -> (&'static str, f64, f64) {
    match p {
        Provider::Openai => ("gpt-6.1-terra", 1.0, 5.0),
        Provider::Gemini => ("gemini-3.5-flash-lite", 0.3, 2.5),
        Provider::Deepseek => ("deepseek-flash", 0.3, 1.2),
    }
}

pub fn article(p: Provider, chars: usize) -> f64 {
    let (_, input, output) = price(p);
    ((chars as f64 / CHARS_PER_TOKEN + FIXED_TOKENS) * input + ANSWER_TOKENS * output) / 1e6
}

/// Answer and reasoning per document when abstracts are sorted into categories.
const SORT_TOKENS: f64 = 450.0;

/// `chars` counts everything sent: instructions once per request, titles and abstracts.
pub fn sorting(p: Provider, chars: usize, documents: usize) -> f64 {
    let (_, input, output) = price(p);
    (chars as f64 / CHARS_PER_TOKEN * input + documents as f64 * SORT_TOKENS * output) / 1e6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prices_belong_to_the_models_in_use() {
        for p in [Provider::Openai, Provider::Gemini, Provider::Deepseek] {
            assert_eq!(price(p).0, p.chat_model(), "check the price of the new model");
        }
        let long = article(Provider::Openai, 65_000);
        assert!((0.03..0.05).contains(&long), "{long}");
        let thirty = sorting(Provider::Openai, 90_000, 30);
        assert!((0.05..0.15).contains(&thirty), "{thirty}");
        assert!(article(Provider::Openai, 0) > 0.0 && article(Provider::Gemini, 65_000) < long);
    }
}
