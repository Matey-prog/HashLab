# HashLab

Нативний калькулятор хешів для macOS. Інтерфейс написано на SwiftUI, обчислювальне ядро — на Rust; зв’язок між ними забезпечує локальний C ABI. HashLab не надсилає мережевих запитів.

## Можливості

- MD5, SHA-1, SHA-224/256/384/512, SHA3-224/256/384/512, BLAKE2b-512, BLAKE2s-256, SHAKE-128/256, CRC32 та Adler-32.
- Текст UTF-8 без нормалізації; лічильники символів і байтів.
- Вибір файлів через системний macOS file importer та перетягування файлів у вікно.
- Потокове читання файлів із буфером 4 KiB–16 MiB, обчислення у фоновій задачі та SHAKE вихід 1–4096 байтів.
- Пошук і групування алгоритмів, множинний вибір, світла/темна тема, копіювання та експорт TXT/JSON.
- Перевірка очікуваного хешу без урахування регістру з порівнянням сталої тривалості для однакової довжини.
- MD5 і SHA-1 позначені як непридатні для безпекових цілей.

## Вимоги

- macOS 12 або новіша версія.
- Rust stable та Cargo.
- Xcode Command Line Tools зі Swift compiler.
- Для app bundle на Apple Silicon: target `aarch64-apple-darwin`.

## Збірка й запуск

```sh
cargo test
rustup target add aarch64-apple-darwin
./scripts/build-app.sh
open dist/HashLab.app
```

Скрипт збирає Rust static library, компілює SwiftUI застосунок і пакує `dist/HashLab.app` з іконкою. Для DMG:

```sh
hdiutil create -volname HashLab -srcfolder dist/HashLab.app -ov -format UDZO dist/HashLab.dmg
```

## Поточні обмеження

Немає кнопки скасування чи точного відсотка прогресу. Вибрані алгоритми обробляються послідовно; файл перечитується для кожного алгоритму. Збірка не підписана й не notarized, тому macOS може показати Gatekeeper-попередження.
