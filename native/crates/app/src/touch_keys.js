// The software keyboard's Backspace at the start of the text the page mirrors for it, and Delete at its end, edit
// nothing in the hidden text area, so the browser reports no edit: the key is handed to the app instead. A key the app
// already took (a hardware keyboard's) is left alone: `on_key('')` marks the start of each key, before the app's own
// listener on the text area sees it.
//
// The hidden text area is 1px wide, so each of its characters is a line of its own, and the software keyboard moves
// its caret (the space bar's trackpad) by that layout: from the point where the caret shows to the point the finger
// has moved it to. On a touch device the text area is laid out like the editor instead, unseen and out of the
// pointer's way: unwrapped lines in a fixed-pitch font, as large as its text so it never scrolls, and placed so the
// caret is at a fixed point above the keyboard. It is placed after a key, an edit or a touch of the page, never as
// the caret alone moves: moving the text under the keyboard's gesture makes the caret run away.
const LINE_HEIGHT = 22;
let char_width;

function lay_out() {
    if (!matchMedia('(pointer: coarse)').matches) {
        return;
    }
    for (const area of document.querySelectorAll('body > textarea')) {
        Object.assign(area.style, {
            whiteSpace: 'pre', overflow: 'hidden', font: `16px/${LINE_HEIGHT}px ui-monospace, Menlo, monospace`, padding: '0', border: '0', margin: '0',
            resize: 'none', pointerEvents: 'none', caretColor: 'transparent', zIndex: '-1',
        });
        let pending = 0;
        const later = () => {
            clearTimeout(pending);
            // After the app has written the caret its own handling of the event leaves.
            pending = setTimeout(() => place(area), 80);
        };
        for (const event of ['keydown', 'input', 'focus']) {
            area.addEventListener(event, later);
        }
        for (const event of ['pointerup', 'touchend', 'resize']) {
            window.addEventListener(event, later);
        }
        place(area);
        if (location.search.includes('imedebug')) {
            debug(area);
        }
        experiments(area);
    }
}

// Sizes the text area to its text and puts the caret's line a third down the page, its column at the middle.
function place(area) {
    const caret = area.selectionDirection === 'backward' ? area.selectionStart : area.selectionEnd;
    const lines = area.value.split('\n');
    let [line, column] = [0, caret];
    while (line + 1 < lines.length && column > lines[line].length) {
        column -= lines[line].length + 1;
        line += 1;
    }
    char_width ??= (() => {
        const context = document.createElement('canvas').getContext('2d');
        context.font = getComputedStyle(area).font;
        return context.measureText('0').width || 9.6;
    })();
    const longest = lines.reduce((longest, text) => Math.max(longest, text.length), 0);
    // It covers the page from wherever it starts, so a point of the page is a point of it.
    const top = Math.min(0, Math.round(innerHeight / 3 - line * LINE_HEIGHT));
    const left = Math.min(0, Math.round(innerWidth / 2 - column * char_width));
    Object.assign(area.style, {
        width: `${Math.max(innerWidth - left, Math.ceil((longest + 2) * char_width))}px`,
        height: `${Math.max(innerHeight - top, lines.length * LINE_HEIGHT)}px`,
        top: `${top}px`,
        left: `${left}px`,
    });
    area.scrollTop = 0;
    area.scrollLeft = 0;
}

// Trials of why iOS puts the caret at the text's start as the space bar's trackpad begins, picked in the address
// (`?ime=top`, `?ime=visible`, `?ime=top,visible`) until one is known to work on a phone:
// - `visible`: the text area is opaque with unseen text, where WebKit may give no caret rectangle for a transparent one.
// - `top`: the text area is over the page and takes its touches, which go on to the canvas, where WebKit may find the
//   caret's position by a hit test that the canvas over the text area takes.
function experiments(area) {
    const modes = (new URLSearchParams(location.search).get('ime') ?? '').split(',');
    if (modes.includes('visible')) {
        Object.assign(area.style, { opacity: '1', color: 'transparent', background: 'transparent', outline: 'none' });
    }
    if (modes.includes('top')) {
        const canvas = document.querySelector('canvas');
        Object.assign(area.style, { zIndex: '5', pointerEvents: 'auto', touchAction: 'none', userSelect: 'none', webkitUserSelect: 'none', webkitTouchCallout: 'none' });
        for (const type of ['pointerdown', 'pointermove', 'pointerup', 'pointercancel']) {
            area.addEventListener(type, event => {
                event.preventDefault();
                canvas.dispatchEvent(new PointerEvent(type, event));
            });
        }
        area.addEventListener('wheel', event => {
            event.preventDefault();
            canvas.dispatchEvent(new WheelEvent('wheel', event));
        }, { passive: false });
        // The page's own handling of a touch of the text area (placing its caret, selecting a word) is not wanted.
        for (const type of ['touchstart', 'touchmove', 'touchend']) {
            area.addEventListener(type, event => event.cancelable && event.preventDefault(), { passive: false });
        }
    }
}

// `?imedebug` in the address: the text area's last caret moves on the page, to read off a phone.
function debug(area) {
    const log = document.createElement('pre');
    Object.assign(log.style, { position: 'fixed', right: '0', top: '40px', margin: '0', padding: '2px 4px', font: '10px/12px monospace', color: '#0f0', background: '#000c', pointerEvents: 'none', zIndex: '9' });
    document.body.append(log);
    const rows = [];
    const note = what => {
        const line = area.value.slice(0, area.selectionStart).split('\n').length;
        rows.push(`${what} ${area.selectionStart}-${area.selectionEnd}/${area.value.length} l${line} top${area.style.top} st${area.scrollTop}`);
        log.textContent = rows.slice(-12).join('\n');
    };
    document.addEventListener('selectionchange', () => note('sel'));
    for (const event of ['input', 'keydown', 'focus', 'blur']) {
        area.addEventListener(event, () => note(event));
    }
}

export function watch(on_key) {
    lay_out();
    window.addEventListener('keydown', () => on_key(''), true);
    window.addEventListener('keydown', event => {
        const target = event.target;
        if (!(target instanceof HTMLTextAreaElement) || event.defaultPrevented || event.isComposing || event.ctrlKey || event.metaKey || event.altKey) {
            return;
        }
        const caret = target.selectionStart === target.selectionEnd ? target.selectionStart : -1;
        if (event.key === 'Backspace' && caret === 0) {
            on_key('backspace');
        } else if (event.key === 'Delete' && caret === target.value.length) {
            on_key('delete');
        }
    });
}
