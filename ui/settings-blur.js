(() => {
    const key = Symbol.for('vesper.settings.cleanup');
    if (window[key] || !document.documentElement) return;
    const layer = document.createElement('div');
    layer.setAttribute('aria-hidden', 'true');
    layer.style.cssText = 'all:initial!important;display:block!important;position:fixed!important;inset:0!important;z-index:2147483647!important;pointer-events:none!important;backdrop-filter:blur(3px)!important';
    const clear = () => {
        layer.remove();
        window.removeEventListener('pagehide', clear);
        delete window[key];
    };
    document.documentElement.appendChild(layer);
    window[key] = clear;
    window.addEventListener('pagehide', clear);
})();
