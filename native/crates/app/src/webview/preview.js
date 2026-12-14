// The browser's media preview: an element of the page laid over GPUI's canvas where the editor's body is, showing a
// file's bytes through a blob URL. The browser draws the image, the PDF or the player; the app only places it.
const previews = new Map();

export function create(id, mime, bytes) {
    const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
    const box = document.createElement('div');
    box.style.cssText = 'position:fixed;display:none;overflow:auto;box-sizing:border-box;-webkit-overflow-scrolling:touch;';
    let media;
    if (mime.startsWith('image/')) {
        media = document.createElement('img');
        const fit = 'display:block;position:absolute;inset:0;margin:auto;max-width:100%;max-height:100%;cursor:zoom-in;';
        media.style.cssText = fit;
        // A click shows the image at its own size, scrolled in the box, and the next one fits it again.
        media.addEventListener('click', () => {
            const fitted = media.style.maxWidth === '100%';
            media.style.cssText = fitted ? 'display:block;margin:auto;cursor:zoom-out;' : fit;
        });
    } else if (mime.startsWith('video/') || mime.startsWith('audio/')) {
        media = document.createElement(mime.startsWith('video/') ? 'video' : 'audio');
        media.controls = true;
        media.style.cssText = 'display:block;position:absolute;inset:0;margin:auto;max-width:100%;max-height:100%;';
    } else {
        media = document.createElement('iframe');
        media.style.cssText = 'display:block;width:100%;height:100%;border:0;background:#fff;';
        // A phone's browser draws only the first page of a PDF in a frame: the link opens it in the browser's own viewer.
        const link = document.createElement('a');
        link.href = url;
        link.target = '_blank';
        link.rel = 'noopener';
        link.textContent = 'Open in New Tab';
        link.style.cssText = 'position:absolute;top:8px;right:24px;padding:4px 10px;border-radius:4px;background:#0078d4;color:#fff;font:12px system-ui,sans-serif;text-decoration:none;';
        // Only where there is no mouse: a desktop browser's own viewer scrolls through the pages, and the link would cover its toolbar.
        if (matchMedia('(pointer: coarse)').matches) box.appendChild(link);
    }
    media.src = url;
    box.insertBefore(media, box.firstChild);
    document.body.appendChild(box);
    previews.set(id, { box, url });
}

export function place(id, x, y, width, height) {
    const preview = previews.get(id);
    if (!preview) return;
    const style = preview.box.style;
    style.left = x + 'px';
    style.top = y + 'px';
    style.width = width + 'px';
    style.height = height + 'px';
    style.display = 'block';
}

export function hide(id) {
    const preview = previews.get(id);
    if (preview) preview.box.style.display = 'none';
}

export function remove(id) {
    const preview = previews.get(id);
    if (!preview) return;
    preview.box.remove();
    URL.revokeObjectURL(preview.url);
    previews.delete(id);
}
