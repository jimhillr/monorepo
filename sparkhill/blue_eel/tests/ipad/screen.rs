//! What is on the iPad's screen besides Blue Eel's page: the sheets and the
//! file screens, which are iPadOS's own. The Simulator tells macOS what they
//! are, as a screen reader would hear it. It has no list of them, as other
//! apps draw them over Blue Eel, but it does say what is at a place. So this
//! feels the window all over, as a person who can't see it would.

use super::Worked;
use super::built::said;
use std::fmt::Write;
use std::process::Command;

/// Something on the screen, and the middle of it.
#[derive(Debug)]
pub struct Shown {
    pub name: String,
    pub at: (f64, f64),
}

/// Feeling presses nothing. Says each thing it finds that can be used: where
/// its middle is, and its name. Given names, it says only those called so, or
/// that start so as a file's does ("signed, PDF document"), and stops at the
/// first name. The places are 10 apart, for 25 seconds at most.
const FEEL: &str = "\
ObjC.import('Cocoa');
ObjC.bindFunction('AXUIElementCreateApplication', ['id', ['int']]);
ObjC.bindFunction('AXUIElementCopyElementAtPosition', ['int', ['id', 'float', 'float', 'id *']]);
ObjC.bindFunction('AXUIElementCopyAttributeValue', ['int', ['id', 'id', 'id *']]);
ObjC.bindFunction('CFCopyDescription', ['id', ['id']]);
function run(names) {
  const simulator = Application('System Events').processes.byName('Simulator');
  const [left, top] = simulator.windows[0].position();
  const [width, height] = simulator.windows[0].size();
  const app = $.AXUIElementCreateApplication(simulator.unixId());
  const read = (thing, what) => {
    const said = Ref();
    return $.AXUIElementCopyAttributeValue(thing, $(what), said) === 0 ? said[0] : undefined;
  };
  const words = (thing, what) => {
    const value = read(thing, what);
    const said = value && ObjC.unwrap(value);
    return typeof said === 'string' ? said.split(/[\\n\\t]/)[0] : '';
  };
  const middle = (thing, here) => {
    const frame = read(thing, 'AXFrame');
    const box = frame && ObjC.unwrap($.CFCopyDescription(frame)).match(/x:([-\\d.]+) y:([-\\d.]+) w:([-\\d.]+) h:([-\\d.]+)/);
    if (!box) return here;
    const [x, y, w, h] = box.slice(1).map(Number);
    return [x + w / 2, y + h / 2];
  };
  const called = (name) => names.findIndex((is) => name.startsWith(is) && !/^[\\p{L}\\p{N} ]/u.test(name.slice(is.length)));
  const until = Date.now() + 25000;
  const all = {};
  let best;
  feeling: for (const [right, down] of [[0, 0], [10, 10], [10, 0], [0, 10]]) {
    for (let y = top + 5 + down; y < top + height; y += 20) {
      for (let x = left + 5 + right; x < left + width; x += 20) {
        if (Date.now() > until) break feeling;
        const found = Ref();
        if ($.AXUIElementCopyElementAtPosition(app, x, y, found) !== 0) continue;
        const thing = found[0];
        const name = words(thing, 'AXTitle') || words(thing, 'AXDescription') || words(thing, 'AXValue');
        if (!name || all[name]) continue;
        const enabled = read(thing, 'AXEnabled');
        const usable = !enabled || Boolean(ObjC.unwrap(enabled));
        const place = called(name);
        all[name] = [...middle(thing, [x, y]), usable ? name : name + ' (off)'];
        if (place < 0 || !usable || (best && best.place <= place)) continue;
        best = { place, name };
        if (place === 0) break feeling;
      }
    }
  }
  if (!names.length) return Object.values(all).map((one) => one.join('\\t')).join('\\n');
  if (!best) return '';
  return all[best.name].join('\\t');
}";

fn feel(names: &[&str]) -> Worked<Vec<Shown>> {
    let said = said(
        Command::new("osascript")
            .args(["-l", "JavaScript", "-e", FEEL])
            .args(names),
    )?;
    Ok(said.lines().filter_map(shown).collect())
}

/// The first of `names` that is on the screen and can be used.
pub fn find(names: &[&str]) -> Worked<Option<Shown>> {
    Ok(feel(names)?.pop())
}

/// All of it, for whoever reads a failed run.
pub fn everything() -> String {
    let found = match feel(&[]) {
        Ok(found) => found,
        Err(e) => return e.to_string(),
    };
    let mut all = String::new();
    for some in found.chunks(6) {
        let some = some
            .iter()
            .map(|Shown { name, at }| format!("{name:.40} at {:.0}, {:.0}", at.0, at.1));
        let _ = writeln!(all, "  {}", some.collect::<Vec<_>>().join(" | "));
    }
    all
}

fn shown(line: &str) -> Option<Shown> {
    let mut parts = line.split('\t');
    let mut number = || parts.next()?.parse().ok();
    let at = (number()?, number()?);
    let name = parts.next()?.to_owned();
    Some(Shown { name, at })
}
