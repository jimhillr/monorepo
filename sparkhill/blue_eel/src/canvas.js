// The practice canvas: the letter's guide lines, its demonstration, and
// the learner's strokes, recorded for the tracing check. Matches the
// behavior of blue.eel.education's EelCanvas component. `src/device.rs`
// loads this file as a module (`#[wasm_bindgen(module = ...)]`), served
// from Blue Eel's own origin, so the Content Security Policy needs no
// 'unsafe-eval' (SPK-T15). The page reaches it as `window.eelCanvas`,
// which the Bevy screen (`bevy.js`) and the Playwright tests use too.

// At normal size no touch on the canvas zooms the page: app.css gives it
// `touch-action: none` (SPRK-007). A page zoomed in outside the canvas can
// be panned until the canvas fills the screen, though, and then nothing on
// the screen could zoom back out. So `data-zoomed` on the root, while the
// page is zoomed, lets two fingers on the canvas move or zoom it (app.css).
// One finger still draws, and fingers that turn into that gesture leave no
// ink. It is on the root so it holds before Start gives the canvas its
// listeners.
const pageZoomed = () => document.documentElement.hasAttribute('data-zoomed');
if (window.visualViewport) {
  const markZoomed = () => document.documentElement.toggleAttribute('data-zoomed', window.visualViewport.scale > 1.01);
  markZoomed();
  window.visualViewport.addEventListener('resize', markZoomed);
}

// Once a pen (an Apple Pencil, an Android tablet's pen) is in use, fingers
// and palms draw nothing until it has been away PEN_AWAY_MS: long enough to
// lift between strokes, watch the next letter shown and go on, short enough
// that a child who puts the pen down can carry on with a finger. A pen seen
// anywhere on the page counts, hovering or pressing a button too, and it
// stays in use from one letter's page to the next.
const PEN_AWAY_MS = 10000;
let penSeenAt = -Infinity;
// Where a pen has just come down, in client px, until its next event.
let penLanded = null;
const penInUse = () => performance.now() - penSeenAt < PEN_AWAY_MS;
for (const type of ['pointerdown', 'pointermove', 'pointerup', 'pointercancel']) {
  window.addEventListener(type, e => {
    if (e.pointerType !== 'pen') return;
    penSeenAt = performance.now();
    penLanded = type === 'pointerdown' ? {x: e.clientX, y: e.clientY} : null;
  }, {capture: true, passive: true});
}

/**
 * Whether touch `t`, which has just landed, is a pen. Safari says so on the
 * touch. Chromium says so only on the pointer event it sends just before,
 * at the same place. Asking changes nothing, since an earlier page's
 * listeners on the same canvas ask too.
 */
function isPen(t) {
  if (t.touchType === 'stylus') return true;
  return !!penLanded && Math.hypot(t.clientX - penLanded.x, t.clientY - penLanded.y) <= 2;
}

/** A fresh `eelCanvas`, as each practice page mount gets. */
function makeCanvas() {
  // Guide line positions as fractions of canvas height (matching blue.eel.education)
  const CAP_RATIO    = 5  / 85;
  const MEAN_RATIO   = 30 / 85;
  const BASE_RATIO   = 55 / 85;
  const BEARD_RATIO  = 80 / 85;

  let canvas = null;
  let ctx    = null;
  // The canvas this copy of the script listens to. Each practice page
  // mount runs the script again, and the renderer can hand the new page
  // the same canvas element, still carrying the last copy's listeners: a
  // mark on the element would stop this copy from adding its own.
  let listening = null;
  let boundary = {};
  let drawing = false;
  let prevPoint = null;
  let recordedPoints = [];
  let isRecording = false;
  // When recording started, so each point can carry its time in ms (`t`),
  // for the experts' saved tracings (src/labelled.rs).
  let recordStart = 0;
  function stamp(pt) { pt.t = Math.round(performance.now() - recordStart); return pt; }
  let isAnimating = false;
  let animationPoints = [];
  let animationSegment = 0;
  let timePerPoint = 0;
  let then = 0;
  let onAnimationComplete = null;
  let demonstration = [];
  let lastCombined = null;
  let lastTechnique = '';
  // How far the guide lines are drawn closer together than the canvas's
  // own (1 = not at all), so that a long word fits the canvas's width: the
  // word is drawn at the lines' size and checked against them.
  let lineScale = 1;
  // The canvas's size in CSS pixels, which every point, path and guide line
  // is in. The bitmap is `dpr` times larger, so lines stay sharp on a phone
  // or tablet's dense screen; the context's transform scales the drawing.
  let cssWidth = 0;
  let cssHeight = 0;
  let dpr = 1;
  // What the canvas shows besides the lines, so it can be drawn again at a
  // new size: 'blank', 'demo' (the demonstration) or 'marks' (its dots).
  let view = 'blank';
  // Live feedback (the live-feedback mode, src/modes.rs): while recording,
  // ink farther than `reach` line units from the letter is drawn orange
  // and thin, so the learner sees they have left it. Off by default.
  // Ink heading against the letter's stroke there (an o drawn clockwise)
  // is drawn purple and dashed instead.
  let live = false;
  let reach = 0;
  let offPoints = 0;
  let wrongWayPoints = 0;
  // How long each live judgment of this recording took, in ms: the
  // nearest-point searches below walk every demonstration point on each
  // pointer move, so a long word costs the most (e2e/speed.spec.ts holds
  // them to a budget).
  let liveTimes = [];
  // Each demonstration point's direction along its stroke, as a unit
  // vector (zero for a one-point stroke such as a dot).
  let demoDirections = [];
  // Where the pen was when its heading was last judged, and the verdict,
  // which holds until the pen has moved far enough to judge it again.
  let headingFrom = null;
  let wrongWay = false;

  function computeBoundary() {
    // Lines drawn closer together stay centered on the canvas.
    const mid  = cssHeight / 2;
    const line = ratio => mid + (cssHeight * ratio - mid) * lineScale;
    return {
      top:      0,
      capLine:   line(CAP_RATIO),
      meanLine:  line(MEAN_RATIO),
      baseLine:  line(BASE_RATIO),
      beardLine: line(BEARD_RATIO),
      bottom:    cssHeight
    };
  }

  // The colors the canvas draws in. The classic look keeps the live app's
  // own. The design system look (src/look.rs) reads them from its --ds-
  // tokens on the page, so the paper and ink follow the device's dark
  // mode; look.rs's tests hold each stroke to 3:1 against the paper in
  // every scheme Blue Eel's theme has.
  const CLASSIC = {
    paper: '#F9F7F0', lines: '#072A40', user: '#178CA4', eel: '#18B7BE',
    off: '#D9661F', wrong: '#6B3FA0', start: '#5A8100', end: '#B74803',
    dotEdge: 'white'
  };
  const TOKENS = {
    paper: 'surface', lines: 'text', user: 'accent', eel: 'info',
    off: 'warning', wrong: 'data-4', start: 'success', end: 'danger',
    dotEdge: 'surface'
  };
  let colors = CLASSIC;
  function readColors() {
    if (!canvas || !document.documentElement.hasAttribute('data-blueeel-look')) return CLASSIC;
    const style = getComputedStyle(canvas);
    const read = {};
    for (const [part, token] of Object.entries(TOKENS)) {
      read[part] = style.getPropertyValue('--ds-color-' + token).trim() || CLASSIC[part];
    }
    return read;
  }

  function setStyle(type) {
    ctx.lineCap = 'round';
    ctx.strokeStyle = colors.lines;
    ctx.setLineDash([]);
    switch (type) {
      case 'USER':
        ctx.strokeStyle = colors.user; ctx.lineWidth = 15; break;
      case 'OFF_LETTER':
        ctx.strokeStyle = colors.off; ctx.lineWidth = 7; break;
      case 'WRONG_WAY':
        ctx.strokeStyle = colors.wrong; ctx.lineWidth = 7;
        ctx.setLineDash([10, 8]); break;
      case 'EEL':
        ctx.strokeStyle = colors.eel; ctx.lineWidth = 8; break;
      case 'START_CIRCLE':
        ctx.strokeStyle = colors.dotEdge; ctx.fillStyle = colors.start; ctx.lineWidth = 2; break;
      case 'END_CIRCLE':
        ctx.strokeStyle = colors.dotEdge; ctx.fillStyle = colors.end; ctx.lineWidth = 2; break;
      case 'CAP_LINE': case 'BASE_LINE':
        ctx.lineWidth = 6; break;
      case 'MEAN_LINE':
        ctx.lineWidth = 3;
        ctx.setLineDash([cssWidth * 0.04, cssWidth * 0.02875]); break;
      case 'BEARD_LINE':
        ctx.lineWidth = 3; break;
    }
  }

  function paintLine(a, b) {
    ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke();
  }

  // Whether `pt` is farther than `reach` line units from every point of the
  // letter on show; a line unit is a hundredth of cap line to base line.
  function offLetter(pt) {
    if (demonstration.length === 0) return false;
    const unit = (boundary.baseLine - boundary.capLine) / 100;
    const far = reach * unit;
    let best = Infinity;
    for (const d of demonstration) {
      const dx = d.x - pt.x, dy = d.y - pt.y;
      const dd = dx * dx + dy * dy;
      if (dd < best) best = dd;
    }
    return best > far * far;
  }

  // Each point's direction along its stroke: toward the next point, or
  // from the previous one at a stroke's end.
  function directions(points) {
    return points.map((p, i) => {
      const next = points[i + 1];
      const prev = points[i - 1];
      let v = {x: 0, y: 0};
      if (next && next.type !== 'start') v = sub(next, p);
      else if (prev && p.type !== 'start') v = sub(p, prev);
      const m = mag(v);
      return m > 0 ? {x: v.x / m, y: v.y / m} : {x: 0, y: 0};
    });
  }

  // Whether the pen, heading `v` at `pt`, goes against the letter: every
  // stroke point within half the leash heads more than 120 degrees away.
  // One that agrees (a stem drawn down and then back up) clears it.
  function againstLetter(pt, v) {
    const m = mag(v);
    if (m === 0 || demonstration.length === 0) return false;
    const unit = (boundary.baseLine - boundary.capLine) / 100;
    const near = reach * unit / 2;
    let seen = false;
    for (let i = 0; i < demonstration.length; i++) {
      const d = demonstration[i], dir = demoDirections[i];
      const dx = d.x - pt.x, dy = d.y - pt.y;
      if (dx * dx + dy * dy > near * near) continue;
      if (dir.x === 0 && dir.y === 0) return false;
      if ((v.x * dir.x + v.y * dir.y) / m > -0.5) return false;
      seen = true;
    }
    return seen;
  }

  // Judges the pen's heading again once it has moved 4 line units since
  // the last judgment, so a shaky hand doesn't flip it point by point.
  function judgeHeading(b) {
    if (!headingFrom) { headingFrom = b; wrongWay = false; return; }
    const unit = (boundary.baseLine - boundary.capLine) / 100;
    const v = sub(b, headingFrom);
    if (mag(v) < 4 * unit) return;
    wrongWay = againstLetter(b, v);
    headingFrom = b;
  }

  // Draws the learner's ink from `a` to `b`. With live feedback on, ink
  // that has left the letter is orange and thin, and ink going the wrong
  // way along it is purple and dashed.
  function paintInk(a, b) {
    let style = null;
    if (live && isRecording) {
      const t0 = performance.now();
      judgeHeading(b);
      if (offLetter(b)) style = 'OFF_LETTER';
      else if (wrongWay) style = 'WRONG_WAY';
      liveTimes.push(performance.now() - t0);
    }
    if (style === 'OFF_LETTER') offPoints++;
    if (style === 'WRONG_WAY') wrongWayPoints++;
    if (style) setStyle(style);
    paintLine(a, b);
    if (style) setStyle('USER');
  }

  // A new stroke: its heading is judged afresh.
  function startInk(pt) { headingFrom = pt; wrongWay = false; }

  function paintCircle(p, r) {
    ctx.beginPath(); ctx.arc(p.x, p.y, r, 0, 2 * Math.PI, false);
    ctx.fill(); ctx.stroke();
  }

  function clearCanvas() {
    cssWidth  = canvas.clientWidth;
    cssHeight = canvas.clientHeight;
    dpr = window.devicePixelRatio || 1;
    canvas.width  = Math.round(cssWidth * dpr);
    canvas.height = Math.round(cssHeight * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    boundary = computeBoundary();
    colors = readColors();
    canvas.style.background = colors.paper;
    ctx.clearRect(0, 0, cssWidth, cssHeight);

    setStyle('CAP_LINE');
    paintLine({x: 0, y: boundary.capLine},   {x: cssWidth, y: boundary.capLine});
    setStyle('BASE_LINE');
    paintLine({x: 0, y: boundary.baseLine},  {x: cssWidth, y: boundary.baseLine});
    setStyle('BEARD_LINE');
    paintLine({x: 0, y: boundary.beardLine}, {x: cssWidth, y: boundary.beardLine});
    setStyle('MEAN_LINE');
    paintLine({x: 0, y: boundary.meanLine},  {x: cssWidth, y: boundary.meanLine});
    setStyle('USER');
  }

  // --- Path math helpers ---
  function mag(v)      { return Math.sqrt(v.x*v.x + v.y*v.y); }
  function sub(a, b)   { return {x: a.x - b.x, y: a.y - b.y}; }
  function scale(p, s) { return {x: p.x*s, y: p.y*s, type: p.type}; }
  function translate(p, d) { return {x: p.x+d.x, y: p.y+d.y, type: p.type}; }
  function scalePath(path, s) { return path.map(p => scale(p, s)); }
  function translatePath(path, d) { return path.map(p => translate(p, d)); }

  function getBounds(path) {
    if (!path || path.length === 0) return {min:{x:0,y:0}, max:{x:0,y:0}, c:{x:0,y:0}, w:0, h:0};
    const mn = path.reduce((a, b) => ({x: Math.min(a.x,b.x), y: Math.min(a.y,b.y)}));
    const mx = path.reduce((a, b) => ({x: Math.max(a.x,b.x), y: Math.max(a.y,b.y)}));
    return {min:mn, max:mx, w:mx.x-mn.x, h:mx.y-mn.y, c:{x:0.5*(mn.x+mx.x), y:0.5*(mn.y+mx.y)}};
  }

  // The laid-out demonstration in canvas pixels: its cap and base lines on
  // the canvas's, centered across it.
  function fitToCanvas(combined) {
    const srcH = combined.boundary.baseLine - combined.boundary.capLine;
    const dstH = boundary.baseLine - boundary.capLine;
    const s    = dstH / srcH;
    const scaled = scalePath(combined.path, s);
    const bounds = getBounds(scaled);
    return translatePath(scaled, {
      x: cssWidth/2 - bounds.c.x,
      y: boundary.capLine - combined.boundary.capLine * s
    });
  }

  // The line scale at which the combined patterns fit the canvas's width
  // with a margin each side for the start and end dots (at most 1, so a
  // short word or a letter keeps the canvas's own lines).
  function lineScaleToFit(combined) {
    const margin = Math.max(24, cssWidth * 0.05);
    const room   = cssWidth - 2 * margin;
    const width  = getBounds(fitToCanvas(combined)).w;
    return width > room && width > 0 ? room / width : 1;
  }

  // Paints one point of a demonstration: a dot at a stroke's start or end,
  // else the line to the next point.
  function paintPoint(pt, next) {
    if (pt.type === 'start') {
      setStyle('START_CIRCLE'); paintCircle(pt, 13);
    } else if (pt.type === 'end') {
      setStyle('END_CIRCLE'); paintCircle(pt, 13);
    } else {
      setStyle('EEL');
      paintLine(pt, next || pt);
    }
  }

  // The points a technique's demonstration shows: Pattern only the dots.
  function shownPoints(fitted, technique) {
    return technique === 'Pattern'
      ? fitted.filter(p => p.type === 'start' || p.type === 'end')
      : fitted;
  }

  // Fits the guide lines and the last expression to the canvas as it is
  // now, and sets the demonstration path; the fitted points.
  function fitLast() {
    lineScale = 1;
    clearCanvas();
    if (!lastCombined) return [];
    lineScale = lineScaleToFit(lastCombined);
    if (lineScale < 1) clearCanvas();
    const fitted = fitToCanvas(lastCombined);
    demonstration = fitted.map(p => ({x: p.x, y: p.y, type: p.type}));
    demoDirections = directions(demonstration);
    return fitted;
  }

  // The canvas's box changed size (a phone turned, a window resized): fit
  // the bitmap, the guide lines and what was on show to it again, so the
  // letter stays where the learner sees it. Strokes drawn at the old size
  // no longer line up, so they are dropped and the learner draws again.
  function refit() {
    if (!canvas || !canvas.isConnected) return;
    const w = canvas.clientWidth, h = canvas.clientHeight;
    const same = cssWidth === w && cssHeight === h && dpr === (window.devicePixelRatio || 1);
    if (w === 0 || h === 0 || same) return;
    repaint();
  }

  // The page's colors changed (the look was switched, or the device went
  // into or out of dark mode): paint what is on show again in the new
  // colors. Like a new size, it drops strokes already drawn, so it does
  // nothing while the colors are the same (the look is applied again after
  // every save of the settings panel).
  function restyle() {
    if (!canvas || !canvas.isConnected || canvas.clientWidth === 0) return;
    if (JSON.stringify(readColors()) === JSON.stringify(colors)) return;
    repaint();
  }

  // Fits and paints the guide lines and whatever was on show again.
  function repaint() {
    drawing = false;
    prevPoint = null;
    if (isRecording) { recordedPoints = []; showDrawn(false); }
    const fitted = fitLast();
    if (view === 'marks') {
      paintMarks(fitted);
    } else if (view === 'demo' && lastTechnique !== 'Freeform') {
      const points = shownPoints(fitted, lastTechnique);
      if (isAnimating) {
        // Start the demonstration again at the new size.
        animationPoints = points;
        animationSegment = 0;
      } else {
        points.forEach((pt, i) => paintPoint(pt, points[i + 1]));
      }
    }
    setStyle('USER');
  }

  // The start and end dots of each stroke, for the Pattern technique.
  function paintMarks(fitted) {
    for (const pt of fitted) {
      if (pt.type === 'start' || pt.type === 'end') paintPoint(pt);
    }
  }

  // --- Animation ---
  function animateStep() {
    if (!isAnimating) return;
    requestAnimationFrame(animateStep);
    const now = Date.now();
    if (now - then < timePerPoint) return;
    then = now;

    if (animationSegment >= animationPoints.length) {
      setStyle('USER');
      isAnimating = false;
      if (onAnimationComplete) onAnimationComplete();
      return;
    }
    paintPoint(animationPoints[animationSegment], animationPoints[animationSegment + 1]);
    animationSegment++;
  }

  // --- Public API ---
  return {
    init(canvasId, animComplete) {
      canvas = document.getElementById(canvasId);
      if (!canvas) return false;
      ctx = canvas.getContext('2d');
      onAnimationComplete = animComplete;
      clearCanvas();
      // init runs on mount and on every Start: add the listeners only once
      // per canvas, or each stroke would be recorded once per call.
      if (listening === canvas) return true;
      listening = canvas;
      // Fit again whenever the canvas's box changes size.
      if (window.ResizeObserver) {
        new ResizeObserver(() => requestAnimationFrame(refit)).observe(canvas);
      } else {
        window.addEventListener('resize', () => requestAnimationFrame(refit));
      }
      // Paint again in the new colors when the device's scheme or contrast
      // setting changes, which the design system look follows.
      if (window.matchMedia) {
        for (const query of ['(prefers-color-scheme: dark)', '(prefers-contrast: more)']) {
          const list = window.matchMedia(query);
          if (list.addEventListener) list.addEventListener('change', () => requestAnimationFrame(restyle));
        }
      }
      // A stroke ends where the pen or finger lifts or leaves the canvas.
      const endStroke = () => {
        if (!drawing) return;
        if (prevPoint && isRecording) recordedPoints.push(stamp({x: prevPoint.x, y: prevPoint.y, type: 'end'}));
        drawing = false;
      };
      // Set up mouse listeners
      canvas.addEventListener('mousedown',  e => {
        if (isAnimating) return;
        drawing = true;
        const r = canvas.getBoundingClientRect();
        const pt = {x: e.clientX - r.left, y: e.clientY - r.top, type: 'start'};
        prevPoint = pt;
        startInk(pt);
        if (isRecording) recordedPoints.push(stamp(pt));
      });
      canvas.addEventListener('mousemove', e => {
        if (!drawing) return;
        const r = canvas.getBoundingClientRect();
        const pt = {x: e.clientX - r.left, y: e.clientY - r.top};
        paintInk(prevPoint, pt);
        if (isRecording) recordedPoints.push(stamp(pt));
        prevPoint = pt;
      });
      canvas.addEventListener('mouseup',    endStroke);
      canvas.addEventListener('mouseleave', endStroke);
      // Touch listeners. One finger draws: the first to touch the canvas.
      // Another touch while it is down, such as a palm resting on the
      // screen or a second finger, draws nothing and ends nothing. A stroke
      // also ends where that finger leaves the canvas, as with the mouse,
      // and does not start again if it comes back before lifting.
      //
      // A child often rests a hand on the screen before the finger touches
      // it (SPRK-007), so two rules keep a palm that lands first from
      // taking the stroke:
      // - A touch the browser reports as broad (Touch.radiusX or radiusY
      //   past PALM_RADIUS CSS px) is a palm, and never draws.
      // - While the drawing touch has not yet moved STILL_PX from where it
      //   landed, a touch that lands after it may take the stroke over: if
      //   that later touch moves STILL_PX, or lifts, before the first one
      //   moves, it is the finger. The first touch's start and any ink it
      //   drew are wiped, and the first touch draws nothing until it lifts.
      //   Once the first touch moves, it keeps the stroke.
      //
      // A pen goes before every finger. Where it lands it takes the stroke
      // from any finger or palm, whose marks are wiped, and while it is in
      // use (penInUse) no other touch draws.
      const PALM_RADIUS = 40;
      const STILL_PX = 10;
      let touchId = null;
      // Where the drawing touch landed, in client px, and whether it has
      // since moved STILL_PX from there.
      let touchFrom = null;
      let touchMoved = false;
      // Whether the drawing touch is a pen, which no other touch takes over.
      let touchIsPen = false;
      const penDraws = () => touchIsPen && touchId !== null;
      // Touches that landed while the drawing touch was still: where each
      // landed, by identifier.
      const contenders = new Map();
      // The canvas and the recording as they were before the drawing touch
      // landed, so its marks can be wiped if another touch takes over.
      let before = null;
      const broad = t => (t.radiusX || 0) > PALM_RADIUS || (t.radiusY || 0) > PALM_RADIUS;
      const far = (t, from) => Math.hypot(t.clientX - from.x, t.clientY - from.y) > STILL_PX;
      const snapshot = () => {
        const bitmap = document.createElement('canvas');
        bitmap.width = canvas.width;
        bitmap.height = canvas.height;
        if (bitmap.width > 0 && bitmap.height > 0) bitmap.getContext('2d').drawImage(canvas, 0, 0);
        return {
          bitmap, recorded: recordedPoints.length,
          off: offPoints, wrong: wrongWayPoints, times: liveTimes.length,
        };
      };
      const restore = s => {
        if (s.bitmap.width === canvas.width && s.bitmap.height === canvas.height) {
          ctx.save();
          ctx.setTransform(1, 0, 0, 1, 0, 0);
          ctx.clearRect(0, 0, canvas.width, canvas.height);
          if (canvas.width > 0 && canvas.height > 0) ctx.drawImage(s.bitmap, 0, 0);
          ctx.restore();
        }
        recordedPoints.length = Math.min(recordedPoints.length, s.recorded);
        offPoints = s.off;
        wrongWayPoints = s.wrong;
        liveTimes.length = Math.min(liveTimes.length, s.times);
      };
      // Starts a stroke for touch `id` at client point (x, y).
      const beginTouch = (id, x, y) => {
        before = snapshot();
        touchId = id;
        touchFrom = {x, y};
        touchMoved = false;
        touchIsPen = false;
        contenders.clear();
        drawing = true;
        const r = canvas.getBoundingClientRect();
        const pt = {x: x - r.left, y: y - r.top, type: 'start'};
        prevPoint = pt;
        startInk(pt);
        if (isRecording) recordedPoints.push(stamp(pt));
      };
      // Touch `id`, which landed at `from` while the drawing touch was
      // still, is the finger: wipe the drawing touch's marks and start the
      // stroke where `id` landed.
      const handOver = (id, from) => {
        if (before) restore(before);
        drawing = false;
        beginTouch(id, from.x, from.y);
      };
      // Wipes the drawing touch's marks: it was no stroke after all.
      const dropTouch = () => {
        if (touchId === null) return;
        if (before) restore(before);
        touchId = null;
        contenders.clear();
        drawing = false;
      };
      // Draws the stroke on to touch `t`'s point, or ends it if `t` has left
      // the canvas.
      const moveTouch = t => {
        if (!drawing) return;
        const r = canvas.getBoundingClientRect();
        if (t.clientX < r.left || t.clientX > r.right || t.clientY < r.top || t.clientY > r.bottom) {
          endStroke();
          return;
        }
        const pt = {x: t.clientX - r.left, y: t.clientY - r.top};
        paintInk(prevPoint, pt);
        if (isRecording) recordedPoints.push(stamp(pt));
        prevPoint = pt;
      };
      canvas.addEventListener('touchstart', e => {
        const landed = [...e.changedTouches];
        const pen = landed.find(isPen);
        if (pen) penSeenAt = performance.now();
        // A pen's stroke is never half of a pinch, on a zoomed page either.
        if (!pageZoomed() || pen || penDraws()) e.preventDefault();
        if (isAnimating || penDraws()) return;
        if (pen) {
          dropTouch();
          beginTouch(pen.identifier, pen.clientX, pen.clientY);
          touchIsPen = true;
        }
        if (penInUse()) return;
        for (const t of landed) {
          if (broad(t)) continue;
          if (touchId === null) beginTouch(t.identifier, t.clientX, t.clientY);
          else if (!touchMoved) contenders.set(t.identifier, {x: t.clientX, y: t.clientY});
        }
      }, {passive: false});
      canvas.addEventListener('touchmove', e => {
        if (penDraws()) penSeenAt = performance.now();
        // Kept from the browser too, or an iPad's handwriting (Scribble) can
        // swallow parts of a Pencil's quick strokes.
        if (e.cancelable && (!pageZoomed() || penDraws())) e.preventDefault();
        for (const t of e.changedTouches) {
          if (t.identifier === touchId) {
            if (!touchMoved && far(t, touchFrom)) { touchMoved = true; contenders.clear(); }
            moveTouch(t);
          } else if (!touchMoved && contenders.has(t.identifier) && far(t, contenders.get(t.identifier))) {
            handOver(t.identifier, contenders.get(t.identifier));
            touchMoved = true;
            moveTouch(t);
          }
        }
      }, {passive: false});
      const liftTouch = e => {
        for (const t of e.changedTouches) {
          if (t.identifier === touchId) {
            if (touchIsPen) penSeenAt = performance.now();
            touchId = null;
            contenders.clear();
            endStroke();
          } else if (contenders.has(t.identifier)) {
            // A tap (dotting an i) by the later touch while the first one
            // rested: the tap is the stroke.
            if (!touchMoved && touchId !== null) {
              handOver(t.identifier, contenders.get(t.identifier));
              touchId = null;
              endStroke();
            }
            contenders.delete(t.identifier);
          }
        }
      };
      canvas.addEventListener('touchend', e => {
        // A zoomed page's touchstart isn't prevented, so without this a tap
        // would also come as a mouse click and draw a second dot.
        if (e.cancelable) e.preventDefault();
        liftTouch(e);
      }, {passive: false});
      // A tablet cancels a touch it has decided is a palm, often as the pen
      // comes near: while a pen is in use, such a touch was no stroke.
      canvas.addEventListener('touchcancel', e => {
        if (!penInUse()) { liftTouch(e); return; }
        for (const t of e.changedTouches) {
          contenders.delete(t.identifier);
          if (t.identifier === touchId) {
            if (touchIsPen) liftTouch(e);
            else dropTouch();
          }
        }
      });
      // A pen that draws as a mouse, as on Windows, sends no touch: it takes
      // the stroke over here. Holding it still there would open a menu.
      canvas.addEventListener('pointerdown', e => {
        if (e.pointerType === 'pen' && !touchIsPen) dropTouch();
      });
      canvas.addEventListener('contextmenu', e => { if (penInUse()) e.preventDefault(); });
      // The browser has taken the fingers on a zoomed page to move or zoom
      // it. Chromium says so only here: its touch events carry on.
      canvas.addEventListener('pointercancel', () => {
        if (pageZoomed() && !touchIsPen) dropTouch();
      });
      return true;
    },

    // Paints the canvas again if the page's colors changed; src/look.rs
    // calls it after switching the look.
    restyle() { restyle(); },

    clear() { if (canvas) { isAnimating = false; view = 'blank'; clearCanvas(); } },

    // A clean canvas with only the last demonstration's start and end dots,
    // for the Pattern technique: the learner draws between them.
    showMarks() {
      if (!canvas) return;
      isAnimating = false;
      view = 'marks';
      // Fitted again, as the canvas may have changed size.
      paintMarks(fitLast());
      setStyle('USER');
    },

    // The technique the last demonstration used.
    technique() { return lastTechnique; },

    startRecording() { recordedPoints = []; offPoints = 0; wrongWayPoints = 0; liveTimes = []; recordStart = performance.now(); isRecording = true; },

    // Turns live feedback on or off; `units` is how far, in line units, ink
    // may stray from the letter (the curves check's leash).
    setLive(on, units) { live = !!on; reach = units; },

    // How many points of this recording were drawn off the letter; for the
    // Playwright tests.
    offLetterPoints() { return offPoints; },

    // How many points of this recording were drawn the wrong way along the
    // letter; for the Playwright tests.
    wrongWayPoints() { return wrongWayPoints; },

    // Whether this recording holds any of the learner's ink.
    hasInk() { return isRecording && recordedPoints.length > 0; },

    // The points of this recording so far, each stroke's `start` and `end`
    // marked; for the Playwright touch tests.
    recordedPath() { return recordedPoints.map(p => ({x: p.x, y: p.y, type: p.type})); },

    // How long each live-feedback judgment of this recording took, in ms;
    // for the Playwright speed test.
    liveTimesMs() { return liveTimes; },

    // The learner's strokes and the guide lines, as JSON; src/tracing_check/
    // checks them against the letter's pattern.
    stopRecording() {
      isRecording = false;
      return JSON.stringify({boundary, path: recordedPoints});
    },

    // The last demonstration's path in canvas pixels, with each stroke's
    // `start` and `end`. The Playwright tests trace it to pass a letter.
    demonstrationPath() { return demonstration; },

    // Demonstrates a letter or word laid out by Rust (src/letters/layout.rs):
    // its guide lines and evenly spaced points in line units.
    drawLetter(demonstrationJson, technique) {
      if (!canvas) return;
      lastCombined = JSON.parse(demonstrationJson);
      lastTechnique = technique;
      view = 'demo';
      const fitted = fitLast();
      if (!fitted || fitted.length === 0 || technique === 'Freeform') {
        setTimeout(() => { if (onAnimationComplete) onAnimationComplete(); }, 1200);
        return;
      }
      animationSegment = 0;
      animationPoints  = shownPoints(fitted, technique);
      timePerPoint = technique === 'Pattern' ? 400 : 3000 / animationPoints.length;
      then = Date.now();
      isAnimating = true;
      animateStep();
    }
  };
}

/** Calls `method` on the page's screen, if there is one. */
function call(method, ...args) {
  const screen = window.eelCanvas;
  return screen && screen[method] ? screen[method](...args) : undefined;
}

/** Marks the demonstration done, for the page and the Playwright tests. */
function demonstrated() {
  window._eelAnimDone = true;
}

/** What last touched a canvas: 'mouse', 'touch' or 'pen', or '' before anything has. */
let drewWith = '';
let watchingPointer = false;
/** Whether a finger, pen or mouse button that went down on a canvas is still down. */
let penDown = false;

/**
 * Marks the practice page once the learner has drawn and lifted, so its
 * Done button stands out (`.practice[data-drawn]` in app.css). Only the
 * page's look follows the mark: the recording and its check never do.
 */
function showDrawn(drawn) {
  for (const page of document.querySelectorAll('.practice')) page.toggleAttribute('data-drawn', drawn);
}

/** The pen lifted: says so if it left ink. The Bevy screen doesn't say, so a lift there counts. */
function penLifted() {
  if (!penDown) return;
  penDown = false;
  showDrawn(call('hasInk') ?? true);
}

const calls = {
  /** Puts a fresh `window.eelCanvas` in place. */
  'canvas.install'() {
    window.eelCanvas = makeCanvas();
    if (!watchingPointer) {
      watchingPointer = true;
      document.addEventListener('pointerdown', (e) => {
        if (!(e.target instanceof HTMLCanvasElement)) return;
        // A palm beside a pen isn't what drew.
        if (e.pointerType !== 'touch' || !penInUse()) drewWith = e.pointerType;
        penDown = true;
        showDrawn(false);
      }, { capture: true, passive: true });
      for (const lift of ['pointerup', 'pointercancel']) {
        document.addEventListener(lift, penLifted, { capture: true, passive: true });
      }
    }
    return 'ok';
  },
  /** How wide the window is and what the last drawing was drawn with, as JSON, for an expert's note (`src/experts/practice_note.rs`). */
  'canvas.device'() {
    const coarse = window.matchMedia && window.matchMedia('(pointer: coarse)').matches;
    return JSON.stringify({ width: window.innerWidth, input: drewWith || (coarse ? 'touch' : 'mouse') });
  },
  /** Starts drawing on the canvas with id `id`. */
  'canvas.init'(id) { call('init', id, demonstrated); return 'ok'; },
  'canvas.clear'() { call('clear'); return 'ok'; },
  'canvas.showMarks'() { call('showMarks'); return 'ok'; },
  'canvas.startRecording'() { showDrawn(false); call('startRecording'); return 'ok'; },
  'canvas.setLive'(live, units) { call('setLive', live, units); return 'ok'; },
  /** Demonstrates `demonstration` (JSON from src/letters/layout.rs) the way `technique` shows it. */
  'canvas.drawLetter'(demonstration, technique) { call('drawLetter', demonstration, technique); return 'ok'; },
  /** The recording so far, as JSON; the Bevy screen answers with a promise. */
  'canvas.stopRecording'() { return call('stopRecording'); },
  /** Marks the demonstration done at once, for a letter with none. */
  'canvas.demonstrated'() { demonstrated(); return 'ok'; },
};

/** Runs the call `name` with `args`; Rust awaits what it returns. */
export function run(name, args) {
  const found = calls[name];
  if (!found) throw new Error('Blue Eel has no canvas call ' + name);
  return found(...args);
}
