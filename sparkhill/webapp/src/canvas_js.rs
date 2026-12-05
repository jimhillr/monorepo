/// JavaScript for the canvas-based letter tracing component.
/// Matches the behavior of blue.eel.education's EelCanvas component.
pub const CANVAS_JS: &str = r#"
window.eelCanvas = (function() {
  // Guide line positions as fractions of canvas height (matching blue.eel.education)
  const CAP_RATIO    = 5  / 85;
  const MEAN_RATIO   = 30 / 85;
  const BASE_RATIO   = 55 / 85;
  const BEARD_RATIO  = 80 / 85;

  let canvas = null;
  let ctx    = null;
  let boundary = {};
  let drawing = false;
  let prevPoint = null;
  let recordedPoints = [];
  let isRecording = false;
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

  function computeBoundary() {
    // Lines drawn closer together stay centred on the canvas.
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

  function setStyle(type) {
    ctx.lineCap = 'round';
    ctx.strokeStyle = '#072A40';
    ctx.setLineDash([]);
    switch (type) {
      case 'USER':
        ctx.strokeStyle = '#178CA4'; ctx.lineWidth = 15; break;
      case 'EEL':
        ctx.strokeStyle = '#18B7BE'; ctx.lineWidth = 8; break;
      case 'START_CIRCLE':
        ctx.strokeStyle = 'white'; ctx.fillStyle = '#5A8100'; ctx.lineWidth = 2; break;
      case 'END_CIRCLE':
        ctx.strokeStyle = 'white'; ctx.fillStyle = '#B74803'; ctx.lineWidth = 2; break;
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
    canvas.style.background = '#F9F7F0';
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

  function normalizePattern(p) {
    const bnd = p.boundary;
    const s   = 100 / (bnd.baseLine - bnd.capLine);
    const scaled = scalePath(p.path, s);
    const bounds = getBounds(scaled);
    return { letter: p.letter, boundary: {top:bnd.top*s, capLine:bnd.capLine*s,
      meanLine:bnd.meanLine*s, baseLine:bnd.baseLine*s,
      beardLine:bnd.beardLine*s, bottom:bnd.bottom*s},
      path: translatePath(scaled, {x:-bounds.min.x, y:0}) };
  }

  function combinePatterns(patterns) {
    const gap = 15;
    const normed = patterns.map(p => normalizePattern(p));
    let combined = [];
    for (const n of normed) {
      const offset = combined.length ? getBounds(combined).max.x + gap : 0;
      combined = combined.concat(translatePath(n.path, {x:offset, y:0}));
    }
    return { boundary: normed[0].boundary, path: combined };
  }

  // The combined patterns in canvas pixels: their cap and base lines on the
  // canvas's, centred across it.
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
    drawing = false;
    prevPoint = null;
    if (isRecording) recordedPoints = [];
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
      if (canvas.dataset.eelListeners) return true;
      canvas.dataset.eelListeners = 'true';
      // Fit again whenever the canvas's box changes size.
      if (window.ResizeObserver) {
        new ResizeObserver(() => requestAnimationFrame(refit)).observe(canvas);
      } else {
        window.addEventListener('resize', () => requestAnimationFrame(refit));
      }
      // A stroke ends where the pen or finger lifts or leaves the canvas.
      const endStroke = () => {
        if (!drawing) return;
        if (prevPoint && isRecording) recordedPoints.push({x: prevPoint.x, y: prevPoint.y, type: 'end'});
        drawing = false;
      };
      // Set up mouse listeners
      canvas.addEventListener('mousedown',  e => {
        if (isAnimating) return;
        drawing = true;
        const r = canvas.getBoundingClientRect();
        const pt = {x: e.clientX - r.left, y: e.clientY - r.top, type: 'start'};
        prevPoint = pt;
        if (isRecording) recordedPoints.push(pt);
      });
      canvas.addEventListener('mousemove', e => {
        if (!drawing) return;
        const r = canvas.getBoundingClientRect();
        const pt = {x: e.clientX - r.left, y: e.clientY - r.top};
        paintLine(prevPoint, pt);
        if (isRecording) recordedPoints.push(pt);
        prevPoint = pt;
      });
      canvas.addEventListener('mouseup',    endStroke);
      canvas.addEventListener('mouseleave', endStroke);
      // Touch listeners
      canvas.addEventListener('touchstart', e => {
        e.preventDefault();
        if (isAnimating) return;
        drawing = true;
        const r = canvas.getBoundingClientRect();
        const t = e.targetTouches[0];
        const pt = {x: t.clientX - r.left, y: t.clientY - r.top, type: 'start'};
        prevPoint = pt;
        if (isRecording) recordedPoints.push(pt);
      }, {passive: false});
      canvas.addEventListener('touchmove', e => {
        if (!drawing) return;
        const r = canvas.getBoundingClientRect();
        const t = e.targetTouches[0];
        const pt = {x: t.clientX - r.left, y: t.clientY - r.top};
        paintLine(prevPoint, pt);
        if (isRecording) recordedPoints.push(pt);
        prevPoint = pt;
      }, {passive: true});
      canvas.addEventListener('touchend',    endStroke);
      canvas.addEventListener('touchcancel', endStroke);
      return true;
    },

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

    startRecording() { recordedPoints = []; isRecording = true; },

    // The learner's strokes and the guide lines, as JSON; src/tracing_check.rs
    // checks them against the letter's pattern.
    stopRecording() {
      isRecording = false;
      return JSON.stringify({boundary, path: recordedPoints});
    },

    // The last demonstration's path in canvas pixels, with each stroke's
    // `start` and `end`. The Playwright tests trace it to pass a letter.
    demonstrationPath() { return demonstration; },

    drawLetter(patternsJson, technique) {
      if (!canvas) return;
      const patterns = JSON.parse(patternsJson);
      const combined = combinePatterns(patterns);
      lastCombined = combined;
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
})();
"#;
