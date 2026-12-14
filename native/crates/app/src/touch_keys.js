// The software keyboard's Backspace at the start of the text the page mirrors for it, and Delete at its end, edit
// nothing in the hidden text area, so the browser reports no edit: the key is handed to the app instead. A key the app
// already took (a hardware keyboard's) is left alone: `on_key('')` marks the start of each key, before the app's own
// listener on the text area sees it.
//
// The hidden text area is 1px wide, so each of its characters is a line of its own: the software keyboard's caret
// moves (the space bar's trackpad) follow that layout and jump. On a touch device it is laid out like the editor
// instead: unwrapped lines in a fixed-pitch font above the keyboard, still unseen and out of the pointer's way.
function lay_out() {
    if (!matchMedia('(pointer: coarse)').matches) {
        return;
    }
    for (const area of document.querySelectorAll('body > textarea')) {
        Object.assign(area.style, {
            width: '100vw', height: '30vh', whiteSpace: 'pre', overflow: 'hidden', font: '16px/22px ui-monospace, Menlo, monospace',
            padding: '0', border: '0', margin: '0', resize: 'none', pointerEvents: 'none', caretColor: 'transparent', zIndex: '-1',
        });
        document.addEventListener('selectionchange', () => reveal(area));
        area.addEventListener('input', () => reveal(area));
    }
}

const LINE_HEIGHT = 22;
let char_width;

// Scrolls the text area so its caret is inside it. The browser does not do so for a selection a script sets, and the
// software keyboard starts its caret moves from where the caret shows: a caret scrolled out of the text area jumped
// to its first line. Near an edge it scrolls by as little as shows the caret, as a text field does under the gesture.
function reveal(area) {
    if (document.activeElement !== area) {
        return;
    }
    const caret = area.selectionEnd === area.selectionStart || area.selectionDirection !== 'backward' ? area.selectionEnd : area.selectionStart;
    const before = area.value.slice(0, caret);
    const line_start = before.lastIndexOf('\n') + 1;
    let line = 0;
    for (let at = before.indexOf('\n'); at !== -1; at = before.indexOf('\n', at + 1)) {
        line += 1;
    }
    char_width ??= (() => {
        const context = document.createElement('canvas').getContext('2d');
        context.font = getComputedStyle(area).font;
        return context.measureText('0').width || 9.6;
    })();
    area.scrollTop = scrolled(area.scrollTop, line * LINE_HEIGHT, LINE_HEIGHT, area.clientHeight, 2 * LINE_HEIGHT);
    area.scrollLeft = scrolled(area.scrollLeft, (caret - line_start) * char_width, char_width, area.clientWidth, 4 * char_width);
}

// The scroll offset that shows the span from `start` of `size` in a view of `extent`, `margin` from its edges: the
// least change of `offset` that does, or the span centered when it is a view or more away.
function scrolled(offset, start, size, extent, margin) {
    if (start < offset - extent || start > offset + 2 * extent) {
        return Math.max(0, start - extent / 2);
    }
    if (start < offset + margin) {
        return Math.max(0, start - margin);
    }
    if (start + size > offset + extent - margin) {
        return start + size + margin - extent;
    }
    return offset;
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
