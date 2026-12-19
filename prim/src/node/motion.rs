//! Motion: a param's value over time. A track holds keys (a time and a
//! value) and goes from one to the next, straight or eased, once, round
//! and round, or back and forth. A text param steps to each key's text.

use super::{Formula, number_text};
use crate::Error;
use crate::expr::{Env, Value};
use crate::json::Value as Json;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ease {
    Linear,
    /// Slow at each key, fastest between (smoothstep).
    Smooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    /// Holds the last key after it.
    Once,
    /// Starts again from the first.
    Loop,
    /// Plays back to the first, then forward again.
    PingPong,
}

/// A param over time: keys in time order, seconds from 0.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub param: String,
    pub keys: Vec<(f64, Formula)>,
    pub ease: Ease,
    pub repeat: Repeat,
}

impl Track {
    /// From `from` to `to` over `seconds`.
    pub fn between(param: &str, from: f64, to: f64, seconds: f64, repeat: Repeat) -> Track {
        Track {
            param: param.to_string(),
            keys: vec![(0.0, Formula::number(from)), (seconds.max(1e-3), Formula::number(to))],
            ease: Ease::Smooth,
            repeat,
        }
    }

    /// How long one pass takes.
    pub fn length(&self) -> f64 {
        self.keys.last().map_or(0.0, |k| k.0)
    }

    /// Time `t` folded into one pass.
    fn local(&self, t: f64) -> f64 {
        let len = self.length();
        if len <= 0.0 {
            return 0.0;
        }
        match self.repeat {
            Repeat::Once => t.clamp(0.0, len),
            Repeat::Loop => t.rem_euclid(len),
            Repeat::PingPong => {
                let u = t.rem_euclid(2.0 * len);
                if u > len { 2.0 * len - u } else { u }
            }
        }
    }

    /// Its value at `t` seconds, each key's formula over `env` (the node's
    /// names without this track).
    pub fn value(&self, t: f64, env: &Env) -> Result<Value, Error> {
        let t = self.local(t);
        let Some(next) = self.keys.iter().position(|k| k.0 > t) else {
            return self.keys.last().map_or(Ok(Value::Number(0.0)), |k| k.1.eval(env));
        };
        if next == 0 {
            return self.keys[0].1.eval(env);
        }
        let ((t0, f0), (t1, f1)) = (&self.keys[next - 1], &self.keys[next]);
        let (a, b) = (f0.eval(env)?, f1.eval(env)?);
        let (Value::Number(a), Value::Number(b)) = (&a, &b) else { return Ok(a) };
        let mut u = if t1 > t0 { (t - t0) / (t1 - t0) } else { 1.0 };
        if self.ease == Ease::Smooth {
            u = u * u * (3.0 - 2.0 * u);
        }
        Ok(Value::Number(a + (b - a) * u))
    }

    /// A track as a node document writes it: `{param, keys: [[seconds, value]], ease, repeat}`.
    pub fn from_json(v: &Json) -> Result<Track, Error> {
        let param = v.get("param").and_then(Json::as_str).ok_or_else(|| Error("a track: no \"param\"".into()))?;
        let what = format!("track {param}");
        let keys = v
            .get("keys")
            .and_then(Json::as_array)
            .ok_or_else(|| Error(format!("{what}: no \"keys\"")))?
            .iter()
            .map(|k| match k.as_array() {
                Some([t, x]) => {
                    let t = t.as_f64().ok_or_else(|| Error(format!("{what}: a key's time {t:?}")))?;
                    let x = match x {
                        Json::String(s) => s.clone(),
                        x => number_text(x.as_f64().ok_or_else(|| Error(format!("{what}: a key's value {x:?}")))?),
                    };
                    Ok((t, Formula::new(&x)?))
                }
                _ => Err(Error(format!("{what}: a key is [seconds, value]"))),
            })
            .collect::<Result<Vec<_>, Error>>()?;
        if keys.is_empty() || keys.windows(2).any(|w| w[1].0 < w[0].0) || keys[0].0 < 0.0 {
            return Err(Error(format!("{what}: keys from 0 seconds on, in time order")));
        }
        let ease = match v.get("ease").and_then(Json::as_str) {
            None | Some("smooth") => Ease::Smooth,
            Some("linear") => Ease::Linear,
            Some(e) => return Err(Error(format!("{what}: ease {e:?}: linear or smooth"))),
        };
        let repeat = match v.get("repeat").and_then(Json::as_str) {
            None | Some("once") => Repeat::Once,
            Some("loop") => Repeat::Loop,
            Some("pingpong") => Repeat::PingPong,
            Some(r) => return Err(Error(format!("{what}: repeat {r:?}: once, loop or pingpong"))),
        };
        Ok(Track { param: param.to_string(), keys, ease, repeat })
    }

    pub fn to_json(&self) -> Json {
        let keys = self.keys.iter().map(|(t, f)| {
            let v = f.constant().map_or_else(|| Json::String(f.text().to_string()), Json::Number);
            Json::Array(vec![Json::Number(*t), v])
        });
        let mut o =
            vec![("param".to_string(), Json::String(self.param.clone())), ("keys".into(), Json::Array(keys.collect()))];
        if self.ease == Ease::Linear {
            o.push(("ease".into(), Json::String("linear".into())));
        }
        match self.repeat {
            Repeat::Once => {}
            Repeat::Loop => o.push(("repeat".into(), Json::String("loop".into()))),
            Repeat::PingPong => o.push(("repeat".into(), Json::String("pingpong".into()))),
        }
        Json::Object(o)
    }
}

impl super::Node {
    /// The longest track's pass: how long its motion runs before it repeats
    /// or holds (0: none).
    pub fn duration(&self) -> f64 {
        self.motion.iter().map(Track::length).fold(0.0, f64::max)
    }

    /// `values` with each tracked param at `t` seconds (a value given for a
    /// tracked param is overridden: the track plays it).
    pub fn values_at(&self, values: &[(String, String)], t: f64) -> Result<Vec<(String, String)>, Error> {
        if self.motion.is_empty() {
            return Ok(values.to_vec());
        }
        let env = self.names(values)?;
        let mut out: Vec<(String, String)> =
            values.iter().filter(|(k, _)| !self.motion.iter().any(|m| m.param == *k)).cloned().collect();
        for m in &self.motion {
            if !self.head.params.iter().any(|p| p.name == m.param) {
                return Err(Error(format!("track {}: {} has no param {0}", m.param, self.key())));
            }
            out.push((m.param.clone(), super::value_text(&m.value(t, &env)?)));
        }
        Ok(out)
    }
}
