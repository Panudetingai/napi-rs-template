#![deny(clippy::all)]

use napi::bindgen_prelude::*;
use napi_derive::napi;

/// Plain sync function: `sum(1, 2) === 3`
#[napi]
pub fn sum(a: i32, b: i32) -> i32 {
  a + b
}

/// Returns a JS Error on bad input instead of panicking.
#[napi]
pub fn divide(a: f64, b: f64) -> Result<f64> {
  if b == 0.0 {
    return Err(Error::new(Status::InvalidArg, "division by zero"));
  }
  Ok(a / b)
}

/// Async function -> returns a Promise in JS, runs on the tokio runtime.
#[napi]
pub async fn sum_async(values: Vec<f64>) -> f64 {
  values.iter().sum()
}

/// Object passed from/to JS as a plain object.
#[napi(object)]
pub struct Stats {
  pub count: u32,
  pub mean: f64,
}

#[napi]
pub fn stats(values: Vec<f64>) -> Stats {
  let count = values.len() as u32;
  let mean = if count == 0 { 0.0 } else { values.iter().sum::<f64>() / count as f64 };
  Stats { count, mean }
}

/// Class example: `new Counter(5).increment()`
#[napi]
pub struct Counter {
  value: i64,
}

#[napi]
impl Counter {
  #[napi(constructor)]
  pub fn new(start: Option<i64>) -> Self {
    Self { value: start.unwrap_or(0) }
  }

  #[napi]
  pub fn increment(&mut self) -> i64 {
    self.value += 1;
    self.value
  }

  #[napi(getter)]
  pub fn value(&self) -> i64 {
    self.value
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sum_works() {
    assert_eq!(sum(2, 3), 5);
  }

  #[test]
  fn divide_rejects_zero() {
    assert!(divide(1.0, 0.0).is_err());
    assert_eq!(divide(6.0, 3.0).unwrap(), 2.0);
  }

  #[test]
  fn stats_handles_empty() {
    let s = stats(vec![]);
    assert_eq!((s.count, s.mean), (0, 0.0));
    assert_eq!(stats(vec![1.0, 2.0, 3.0]).mean, 2.0);
  }

  #[test]
  fn counter_increments() {
    let mut c = Counter::new(Some(5));
    assert_eq!(c.increment(), 6);
    assert_eq!(c.value(), 6);
  }
}
