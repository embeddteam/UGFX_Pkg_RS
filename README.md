# ugfx

Крейт для Rust-приложений и прошивок с `#![no_std]`. Приложение может реализовать драйвер дисплея на Rust, зарегистрировать свои шрифты и рисовать изображения из Flash. Cargo собирает ядро uGFX 2.9 и расширения из [embeddteam/UGFX_Pkg_Cpp, версия 0.1.1](https://github.com/embeddteam/UGFX_Pkg_Cpp/tree/57fb7a7809ac4745de785d7244355ce09b5caf0b). Для сборки нужны Rust, Cargo и C-компилятор целевой платформы. Исходники ядра входят в пакет.

## Запуск на компьютере

```sh
cargo run --example framebuffer
cargo test
```

В [примере](examples/framebuffer.rs) роль дисплея выполняет массив пикселей. Пример рисует текст двумя шрифтами, BMP и RGB-растр, затем сверяет результат с ожидаемыми пикселями. Встроенный профиль рассчитан на Windows и Linux.

## Подключение к приложению

Добавьте зависимость в `Cargo.toml` приложения. Путь в примере предполагает соседние каталоги крейта и приложения.

```toml
[dependencies]
ugfx = { path = "../UGFX_Pkg_RS" }
```

Поместите `gfxconf.h` в каталог `board/` приложения. В `.cargo/config.toml` корня приложения или workspace укажите:

```toml
[env]
UGFX_BOARD_DIR = { value = "board", relative = true }
```

Запускайте Cargo из этого workspace. Можно также задать абсолютный путь переменной окружения `UGFX_BOARD_DIR`. Один профиль платы применяется ко всему графу зависимостей. В [конфигурации Cortex-M3](examples/cortex-m3/gfxconf.h) показан RAW32, в [профиле компьютера](examples/host-board/gfxconf.h) — выбор ОС, текста, UTF-8 и декодера BMP. Остальные параметры uGFX перечислены в [gfxconf.example.h](vendor/UGFX/ugfx_2.9/gfxconf.example.h).

### Драйвер дисплея на Rust

Реализуйте `DisplayDriver` для объекта платы. В `init` настройте контроллер и верните размеры видимой области. В `draw_pixel` запишите цвет в память дисплея или в кадровый буфер. Для буферизованного вывода реализуйте `flush` и отправляйте накопленные данные по SPI, параллельной шине или через DMA. Цвет в Rust приходит как `Rgb(r, g, b)`, по 8 бит на канал.

Передайте статическую ссылку на драйвер в `Display::init(&PANEL)` один раз на этапе запуска. Инициализация помечена `unsafe`, поскольку запускает глобальное ядро uGFX и зависит от готовности платы и ОС. Драйвер реализует `Sync`. Если конфигурация включает фоновые потоки, обеспечьте синхронизацию доступа к периферии. Для рисования достаточно безопасных методов `Display`.

### Шрифты и изображения

```rust
use ugfx::{Display, Error, Rgb};

fn draw_label(display: &mut Display) -> Result<(), Error> {
    // Один глиф «А» (U+0410), 3 × 3. Старший бит строки задаёт левый пиксель.
    static GLYPH: [u8; 3] = [0b0100_0000, 0b1110_0000, 0b1010_0000];
    display.register_font(c"label", 3, 3, 0x0410, &GLYPH)?; // один раз при запуске
    display.draw_text(2, 2, c"label", c"А", Rgb(255, 255, 255))?;
    display.draw_bitmap(0, 0, 2, 1, &[Rgb(255, 0, 0), Rgb(0, 255, 0)])?;
    display.flush();
    Ok(())
}
```

| Ресурс | Как подключить |
| --- | --- |
| Растровый шрифт на Rust | Передайте в `register_font` имя, ширину, высоту, код первого символа и статический массив 1 бит/пиксель. Глифы идут подряд, каждая строка начинается с нового байта. Имя доступно через реестр шрифтов uGFX. Для текста включите `GDISP_NEED_TEXT` и хотя бы один стартовый шрифт, например `GDISP_INCLUDE_FONT_FIXED_5X8`. Для кириллицы включите `GDISP_NEED_UTF8`. |
| Готовый MCUfont | Включите `GDISP_INCLUDE_USER_FONTS`. Положите файл из конвертера шрифтов рядом с `board/userfonts.h` и подключите его через `#include` в этом заголовке. Файл шрифта компилируется как часть реестра. См. [пример](examples/host-board/userfonts.h). |
| Картинка из файла проекта | `display.draw_image(x, y, include_bytes!("logo.bmp"))?`. Включите `GDISP_NEED_IMAGE` и декодер, например `GDISP_NEED_IMAGE_BMP` или `GDISP_NEED_IMAGE_PNG`. Байты читаются напрямую из среза. |
| Растровая картинка на Rust | Для массива `&[Rgb]` используйте `draw_bitmap`. Пиксели идут по строкам слева направо. Можно рисовать без декодеров и файловой системы. |
| Именованный ресурс | `draw_image_file(x, y, c"logo.bmp")` открывает файл через GFILE. Для ROMFS включите `GFILE_NEED_ROMFS`, преобразуйте ресурсы штатной утилитой uGFX `file2c -dcs` и включите полученные заголовки в `board/romfs_files.h`. |

Если модуль текста или изображений отключён в `gfxconf.h`, соответствующий метод вернёт `Error::Disabled`. Ошибки декодера доступны в `Error::Image(code)`.

### Графические элементы и события GWIN

Включите в `gfxconf.h` параметры `GFX_USE_GWIN`, `GWIN_NEED_BUTTON`, `GWIN_WIDGET_TAGS`, `GFX_USE_GINPUT`, `GDISP_NEED_TEXT` и хотя бы один шрифт. Плата поставляет источник ввода, например драйвер мыши при `GINPUT_NEED_MOUSE`. Rust API работает в `no_std` с обоими вариантами драйвера дисплея.

```rust
use ugfx::{Display, widgets::{Button, Rect, Widget, WidgetError, WidgetEvent, WidgetId}};

const NEXT: WidgetId = WidgetId(1);

fn create_next(display: &mut Display) -> Result<Widget<'static, Button>, WidgetError> {
    let bounds = Rect { x: 10, y: 10, width: 100, height: 30 };
    let mut button = display.button(NEXT, bounds, c"Next")?;
    button.set_visible(true);
    button.focus();
    display.flush();
    Ok(button)
}

enum Msg { NextPage }

fn next_message(display: &mut Display) -> Option<Msg> {
    match display.poll_widget_event() {
        Some(WidgetEvent::ButtonClicked(NEXT)) => Some(Msg::NextPage),
        _ => None,
    }
}
```

Храните возвращённый `Button` в представлении экрана. При его освобождении Rust вызовет `gwinDestroy`. Подпись кнопки должна жить всё время работы программы. Назначайте элементам идентификаторы по смыслу действия. Метод `poll_widget_event` возвращает идентификатор из события `GEVENT_GWIN_BUTTON`. У слушателя GEVENT одно место для ожидающего события, поэтому обрабатывайте его после каждого ввода или регулярно в основном цикле. Если поддержка кнопок или их тегов отключена в профиле платы, `button` вернёт `WidgetError::Disabled`.

Для других элементов используйте общий конструктор `display.widget(rect)`. По умолчанию тег события равен `WidgetId(0)`. Если приложение различает события элементов, задайте тег через `.id(MY_ID)`. Метод `.text(c"...")` задаёт начальную подпись. Завершающий вызов выбирает тип элемента. Включайте соответствующий `GWIN_NEED_*` в профиле платы. Создание выключенного элемента возвращает `WidgetError::Disabled`. У каждого элемента есть методы `set_visible` и `set_enabled`. Меняющуюся подпись можно передать через `set_text_copy(&CStr)`, который копирует строку в память uGFX.

| Конструктор | Работа с элементом |
| --- | --- |
| `button()`, `label()` | Нажатие кнопки, изменение подписи и рамки метки |
| `checkbox()`, `radio(group)` | Чтение и изменение состояния, событие выбора |
| `slider()`, `progress_bar()` | Диапазон, установка и чтение значения |
| `list(multiple)` | Добавление строк, выбор по индексу, проверка состояния и очистка |
| `text_edit(max_bytes)`, `keyboard()` | Поле принимает ввод, `text_into` копирует текст в буфер вызывающего кода. Экранная клавиатура передаёт байты нажатой клавиши |
| `container(border)`, `frame()` | `child(rect)` создаёт дочерний элемент. Координаты заданы относительно родителя |
| `tab_set(border)` | `add_tab` создаёт страницу с собственными дочерними элементами. `select` активирует страницу |
| `image()`, `console()` | Открытие изображения по имени через GFILE и вывод строк в консоль |
| `window()`, `graph()`, `gl3d()` | Рисование линии, осей и серий точек, вывод треугольника в TinyGL. GL3D требует RGB565 и допускает одно активное 3D-окно |

Идентификатор и данные действия приходят в `WidgetEvent`. Например, `CheckboxChanged(id, checked)` содержит новое состояние, а `SliderChanged(id, value)` — позицию. Клавиатура передаёт `KeyPressed` с байтами ввода. Окно с кнопкой закрытия выдаёт `CloseRequested`, после чего приложение решает, скрыть его или освободить. Время жизни дочернего элемента ограничено временем жизни контейнера.

[Пример всех элементов](examples/widgets.rs) работает с кадровым буфером в памяти. Из корня крейта в PowerShell:

```powershell
$env:UGFX_BOARD_DIR = (Resolve-Path examples/widgets-board).Path
cargo run --locked --example widgets
```

### Анимированные переходы между страницами

Метод `display.page(id)` создаёт скрытый контейнер размером с дисплей. Включите `GWIN_NEED_CONTAINER`, `GWIN_WIDGET_TAGS` и `GDISP_NEED_CLIP` в профиле GWIN. Добавляйте кнопки, изображения и другие элементы через `page.child(rect)` и вызывайте у них `set_visible(true)`. Тогда они появятся вместе со страницей и будут двигаться вместе с ней. Для показа начальной страницы вызовите `page.set_visible(true)?`.

```rust
use ugfx::pages::{Page, SlideDirection, SlideError, SlideTransition};

fn open_settings<'a>(home: &'a Page, settings: &'a Page)
    -> Result<SlideTransition<'a>, SlideError>
{
    // Обе страницы сдвигаются влево на 20 пикселей каждые 20 мс.
    SlideTransition::start(home, settings, SlideDirection::Left, 20, 20)
}

// Вызывается из цикла интерфейса по событию таймера.
fn on_timer(slide: &mut SlideTransition<'_>) -> bool {
    slide.tick()
}
```

Сохраните переход и запустите таймер приложения с интервалом `slide.period_ms()`. Каждый `tick()` выводит один кадр. Когда он вернёт `true`, остановите таймер. Исходная страница скрыта и готова к повторному показу, новая находится в точке `(0, 0)`. Если освободить переход раньше, крейт сразу покажет новую страницу. Для обратного движения используйте `Right`, для вертикального — `Up` или `Down`. Во время перехода приложение само решает, обрабатывать ли ввод.

Проверка промежуточных кадров на профиле с виджетами:

```powershell
$env:UGFX_BOARD_DIR = (Resolve-Path examples/widgets-board).Path
cargo test --locked --test page_transition -- --ignored
```

### Существующий драйвер на C

В зависимости укажите `default-features = false`. Добавьте в каталог платы `gfxconf.h`, заголовок возможностей драйвера `gdisp_lld_config.h` и файл `sources.txt` с путями к исходникам LLD и порта. Вызовите `unsafe { Display::init_native() }`. В [примере платы](examples/native-board) приведена полная конфигурация с внешним драйвером RGB565.

Файлы `sources.txt` и `includes.txt` доступны и с Rust-драйвером, например для подключения порта RTOS. Записывайте по одному пути на строку, относительно каталога платы или абсолютному адресу. Пустые строки и строки с `#` в начале пропускаются. В `includes.txt` указывайте каталоги заголовков ОС, HAL и драйверов. C-ядро, адаптер и перечисленные исходники получают один и тот же `gfxconf.h`. Готовые библиотеки BSP и RTOS линкуются в приложении.

### Сборка для Cortex-M3

Установите Rust target `thumbv7m-none-eabi` и добавьте `arm-none-eabi-gcc` в `PATH`. Из корня крейта в PowerShell:

```powershell
$env:UGFX_BOARD_DIR = (Resolve-Path examples/cortex-m3).Path
cargo build --release --lib --target thumbv7m-none-eabi
```

Это собирает библиотеку. Для запуска на плате приложение предоставляет точку входа, настройки линковки, объект драйвера и функции времени RAW32 с C ABI. У `gfxSystemTicks() -> u32` источник времени должен монотонно увеличиваться, а `gfxMillisecondsToTicks(ms: u32) -> u32` переводит миллисекунды в тики этого источника. Обе функции можно реализовать на Rust и экспортировать под указанными именами.

## Состав и лицензия

Rust API охватывает GDISP, шрифты, изображения, графические элементы и события GWIN. В `vendor/UGFX` находятся исходники ядра и `Extended` из зафиксированной ревизии. Для исходников uGFX действуют условия [GFX License](vendor/UGFX/ugfx_2.9/license.html).
