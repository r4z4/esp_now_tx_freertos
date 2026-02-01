FreeRTOS ESP-NOW transmitter:

Details:

1. #[repr(C, packed)] - Ensures the struct layout matches the C/Arduino version exactly for binary compatibility with
   the receiver
2. SimpleRng - I implemented a lightweight LCG random number generator seeded from esp_timer_get_time() since the rand
   crate adds complexity in embedded contexts
3. HubData struct - Matches the receiver's struct definition for seamless communication
4. Unsafe blocks - The ESP-NOW FFI calls require unsafe since they're direct bindings to C functions

To build and flash:

- cd PROJECT_HOME/embedded/esp32/esp_now_transmitter
- cargo build --release
- espflash flash target/riscv32imc-esp-espidf/release/esp_now_transmitter
