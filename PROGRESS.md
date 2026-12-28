# PROGRESS — Vesper

Останнє оновлення: 2026-12-28 (Antigravity)

## Поточний стан
- **Vesper-Rust-0.4.2** — завершено реалізацію та перевірку **Memory Saver**, яку розпочав Codex.
  - Бекенд (`src/saver.rs`, `src/main.rs`, `src/actions.rs`, `src/profile.rs`, `src/web.rs`): додано безпечну десеріалізацію `saver::Mode` (невідомі значення не скидають профіль), скидання `unsafe_request` при новій навігації, юніт-тести у `src/tests.rs`.
  - Інтерфейс (`ui/view.js`, `ui/style.css`, `ui/index.html`): налаштування Memory Saver (`Off`, `Freeze`, `Moderate`, `Balanced`, `Maximum`), список винятків сайтів, перемикач позначки вивантажених вкладок (`rings`), пункт меню `Pin/Unpin tab`, стилі `.tab.pinned` і `.tab.discarded`, виправлення порядку вкладок у DOM при `pin`/`discard`.
  - Анімація запуску (`ui/index.html`, `ui/style.css`, `ui/view.js`): плавний splash-логотип `VESPER` при старті браузера (вимикається, якщо вимкнені анімації).
  - Автономний інсталятор `Vesper-Setup-0.4.2.exe` (`src/bin/setup.rs`, `ui/setup.html`, ~5.2 МБ): двоколонковий темний UI у стилі референсу, вибір папки, ярлики «Пуск» / Робочий стіл, автозапуск Windows, режими встановлення / оновлення / видалення (профіль зберігається), перевірка запущеного браузера, реєстрація у Windows Apps & Features.
  - Перевірки:
    - `.\build.ps1 -Stage -Check` — OK (реліз-збірка, інсталятор + автотест `--test-install`/`--test-uninstall`, `node --check`, 7/7 Rust unit tests, WebView2 `smoke` test OK).
    - `.\tests\memory.ps1 -Runs saver,saver50` — OK:
      - 20 вкладок: RAM `206.1 -> 153.8 MiB`, Private `918.2 -> 334.5 MiB`, процеси `27 -> 10`.
      - 50 вкладок: RAM `385.5 -> 202.9 MiB`, Private `1835.9 -> 387.1 MiB`, процеси `57 -> 10`, `form=preserved`, `pinned=kept`, `reload=65 ms`.

## Що далі
- За запитом користувача: зібрати фінальний `dist` (`.\build.ps1`) і запакувати релізний ZIP для `Vesper-Rust-0.4.2`.
- Перевірити ручне тестування UI (теми Graphite/Black/Light, закріплені вкладки, список винятків).
