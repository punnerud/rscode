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
