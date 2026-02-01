use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::sys::{
    esp_now_add_peer, esp_now_init, esp_now_peer_info_t, esp_now_send, ESP_OK,
};
use esp_idf_svc::wifi::{BlockingWifi, EspWifi};
use esp_idf_svc::{eventloop::EspSystemEventLoop, nvs::EspDefaultNvsPartition};
use log::info;

// --- Topics ---
const TOPIC_ID_KETTLE_THERMO: i32 = 1;
const TOPIC_ID_SINK_THERMO: i32 = 2;
#[allow(dead_code)]
const TOPIC_ID_KETTLE_SOUND: i32 = 3;

// --- Receiver MAC Address ---
// Network Hub Rx 1: 00:4B:12:F2:54:10
const RECEIVER_MAC: [u8; 6] = [0x00, 0x4B, 0x12, 0xF2, 0x54, 0x10];

// --- Random value arrays for simulated readings ---
const KETTLE_RANDOMS: [i32; 9] = [12, 100, 144, 50, 65, 30, 500, 450, 6];
const SINK_RANDOMS: [i32; 9] = [12, 91, 88, 31, 65, 30, 433, 6, 11];

// --- Data structure matching the receiver ---
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
struct HubData {
    topic_id: i32,
    measurement: i32,
}

// FreeRTOS Implemenation

/// Simple pseudo-random number generator (Linear Congruential Generator)
/// Since we don't have access to `rand` crate easily, we use a simple LCG
struct SimpleRng {
    state: u32,
}

impl SimpleRng {
    fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    fn next(&mut self) -> u32 {
        // LCG parameters (same as glibc)
        self.state = self.state.wrapping_mul(1103515245).wrapping_add(12345);
        self.state
    }

    fn next_range(&mut self, max: usize) -> usize {
        (self.next() as usize) % max
    }
}

/// Get a random value from the appropriate array based on topic ID
fn random_from_list(rng: &mut SimpleRng, topic_id: i32) -> i32 {
    let array = match topic_id {
        TOPIC_ID_KETTLE_THERMO => &KETTLE_RANDOMS,
        TOPIC_ID_SINK_THERMO => &SINK_RANDOMS,
        _ => return 0,
    };

    let index = rng.next_range(array.len());
    array[index]
}

/// Take a reading and send it via ESP-NOW
fn take_reading(rng: &mut SimpleRng, topic_id: i32) {
    let measurement = random_from_list(rng, topic_id);

    let data = HubData {
        topic_id,
        measurement,
    };

    info!(
        "Sending ESP-NOW message. Topic ID: {} | Measurement: {}",
        topic_id, measurement
    );

    unsafe {
        let result = esp_now_send(
            RECEIVER_MAC.as_ptr(),
            &data as *const HubData as *const u8,
            std::mem::size_of::<HubData>(),
        );

        if result != ESP_OK as i32 {
            info!("ESP-NOW send failed with error: {}", result);
        }
    }
}

fn main() {
    // Link ESP-IDF patches
    esp_idf_svc::sys::link_patches();

    // Initialize logger
    esp_idf_svc::log::EspLogger::initialize_default();

    info!("ESP-NOW Transmitter Starting...");

    // Get peripherals
    let peripherals = Peripherals::take().unwrap();

    // Initialize WiFi in STA mode (required for ESP-NOW)
    let sys_loop = EspSystemEventLoop::take().unwrap();
    let nvs = EspDefaultNvsPartition::take().unwrap();

    let mut wifi = BlockingWifi::wrap(
        EspWifi::new(peripherals.modem, sys_loop.clone(), Some(nvs)).unwrap(),
        sys_loop,
    )
    .unwrap();

    // Set WiFi to STA mode without connecting (ESP-NOW requirement)
    wifi.set_configuration(&esp_idf_svc::wifi::Configuration::Client(
        esp_idf_svc::wifi::ClientConfiguration::default(),
    ))
    .unwrap();
    wifi.start().unwrap();

    info!("WiFi started in STA mode");

    // Initialize ESP-NOW
    unsafe {
        if esp_now_init() != ESP_OK as i32 {
            info!("ESP-NOW Init Failed");
            return;
        }
        info!("ESP-NOW Initialized");

        // Add peer (receiver)
        let mut peer_info: esp_now_peer_info_t = std::mem::zeroed();
        peer_info.peer_addr = RECEIVER_MAC;
        peer_info.channel = 0;
        peer_info.encrypt = false;

        if esp_now_add_peer(&peer_info) != ESP_OK as i32 {
            info!("Failed to add peer");
            return;
        }
        info!("Peer added successfully: {:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            RECEIVER_MAC[0], RECEIVER_MAC[1], RECEIVER_MAC[2],
            RECEIVER_MAC[3], RECEIVER_MAC[4], RECEIVER_MAC[5]);
    }

    // Initialize RNG with a seed based on ESP32's hardware timer
    // Using esp_timer_get_time() for a better seed
    let seed = unsafe { esp_idf_svc::sys::esp_timer_get_time() as u32 };
    let mut rng = SimpleRng::new(seed);

    info!("Starting main loop...");

    // Main loop - alternates between kettle and sink readings
    loop {
        take_reading(&mut rng, TOPIC_ID_KETTLE_THERMO);
        FreeRtos::delay_ms(2000);

        take_reading(&mut rng, TOPIC_ID_SINK_THERMO);
        FreeRtos::delay_ms(2000);
    }
}
