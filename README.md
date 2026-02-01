ported your Arduino ESP-NOW transmitter to embedded Rust. Here's a summary of the key changes:

Key mappings from Arduino to Rust:
┌────────────────────────────┬──────────────────────────────────────────────────┐
│ Arduino │ Rust │
├────────────────────────────┼──────────────────────────────────────────────────┤
│ WiFi.mode(WIFI_STA) │ BlockingWifi with ClientConfiguration::default() │
├────────────────────────────┼──────────────────────────────────────────────────┤
│ esp_now_init() │ esp_idf_svc::sys::esp_now_init() │
├────────────────────────────┼──────────────────────────────────────────────────┤
│ esp_now_add_peer() │ esp_idf_svc::sys::esp_now_add_peer() │
├────────────────────────────┼──────────────────────────────────────────────────┤
│ esp_now_send() │ esp_idf_svc::sys::esp_now_send() │
├────────────────────────────┼──────────────────────────────────────────────────┤
│ delay(2000) │ FreeRtos::delay_ms(2000) │
├────────────────────────────┼──────────────────────────────────────────────────┤
│ Data struct │ HubData struct with #[repr(C, packed)] │
├────────────────────────────┼──────────────────────────────────────────────────┤
│ srand(time(NULL)) / rand() │ SimpleRng using ESP32's hardware timer as seed │
└────────────────────────────┴──────────────────────────────────────────────────┘
Notable implementation details:

1. #[repr(C, packed)] - Ensures the struct layout matches the C/Arduino version exactly for binary compatibility with
   the receiver
2. SimpleRng - I implemented a lightweight LCG random number generator seeded from esp_timer_get_time() since the rand
   crate adds complexity in embedded contexts
3. HubData struct - Matches the receiver's struct definition for seamless communication
4. Unsafe blocks - The ESP-NOW FFI calls require unsafe since they're direct bindings to C functions

To build and flash:
cd /home/ar3rz/rust/embedded/esp32/esp_now_transmitter
cargo build --release
espflash flash target/riscv32imc-esp-espidf/release/esp_now_transmitter
