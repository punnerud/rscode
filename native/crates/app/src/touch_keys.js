// The software keyboard's Backspace at the start of the text the page mirrors for it, and Delete at its end, edit
// nothing in the hidden text area, so the browser reports no edit: the key is handed to the app instead. A key the app
// already took (a hardware keyboard's) is left alone: `on_key('')` marks the start of each key, before the app's own
// listener on the text area sees it.
export function watch(on_key) {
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
