// The browser's file storage: the files of the app's `/files` folder kept in IndexedDB, one record per path, so they
// are there on the next visit. The page reads them back before the app starts (index.html).
let database;

function open() {
    database ??= new Promise((resolve, reject) => {
        const request = indexedDB.open('rscode-files', 1);
        request.onupgradeneeded = () => request.result.createObjectStore('files');
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
    });
    return database;
}

// `bytes` is a view of the app's memory: copied before the call returns.
export function put(path, bytes) {
    const copy = bytes.slice();
    open().then(db => db.transaction('files', 'readwrite').objectStore('files').put(copy, path)).catch(error => console.error('storing', path, error));
}

export function remove(path) {
    open().then(db => db.transaction('files', 'readwrite').objectStore('files').delete(path)).catch(error => console.error('removing', path, error));
}

// Hands the file to the browser as a download, which a phone saves to its files.
export function download(name, bytes) {
    const url = URL.createObjectURL(new Blob([bytes], { type: 'application/octet-stream' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = name;
    document.body.appendChild(link);
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(url), 60000);
}

// The system's share sheet where the browser has one for files (iOS and Android: Save to Files, send to an app),
// else a download. Called inside the tap, which the share sheet needs.
export function share(name, bytes) {
    const file = new File([bytes.slice()], name, { type: 'application/octet-stream' });
    if (navigator.canShare && navigator.canShare({ files: [file] })) {
        navigator.share({ files: [file] }).catch(error => { if (error.name !== 'AbortError') download(name, file); });
    } else {
        download(name, bytes);
    }
}

// A phone's width: the workbench starts with its side bar closed there.
export function narrow() {
    return window.innerWidth < 800;
}

// An Apple keyboard: its Command key is the shortcut modifier, where the app's bindings name Control.
export function apple() {
    return /Mac|iPhone|iPad|iPod/.test(navigator.platform || navigator.userAgent);
}

// A touch screen without a mouse: a phone or a tablet, where the keyboard shows only for a focused input.
export function touch() {
    return matchMedia('(pointer: coarse)').matches;
}

// The files open as the page loads again for a new display language: the next start opens them again, once.
export function keep_open(paths) {
    try { sessionStorage.setItem('rscode.reopen', paths); } catch {}
}

export function take_open() {
    try {
        const paths = sessionStorage.getItem('rscode.reopen') ?? '';
        sessionStorage.removeItem('rscode.reopen');
        return paths;
    } catch { return ''; }
}
