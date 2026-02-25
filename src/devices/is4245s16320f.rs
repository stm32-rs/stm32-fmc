/// ISI IS{42/45}S16320F SDRAM, speed grade 5
///
/// <https://www.issi.com/WW/pdf/42-45R-S_86400F-16320F.pdf>
#[allow(unused)]
pub mod is4245s16320f_5 {
    use crate::sdram::{SdramChip, SdramConfiguration, SdramTiming};

    const BURST_LENGTH_1: u16 = 0x0000;
    const BURST_LENGTH_2: u16 = 0x0001;
    const BURST_LENGTH_4: u16 = 0x0002;
    const BURST_LENGTH_8: u16 = 0x0004;
    const BURST_TYPE_SEQUENTIAL: u16 = 0x0000;
    const BURST_TYPE_INTERLEAVED: u16 = 0x0008;
    const CAS_LATENCY_2: u16 = 0x0020;
    const CAS_LATENCY_3: u16 = 0x0030;
    const OPERATING_MODE_STANDARD: u16 = 0x0000;
    const WRITEBURST_MODE_PROGRAMMED: u16 = 0x0000;
    const WRITEBURST_MODE_SINGLE: u16 = 0x0200;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Is4245s16320f;

    impl SdramChip for Is4245s16320f {
        /// Value of the mode register
        const MODE_REGISTER: u16 = BURST_LENGTH_4
            | BURST_TYPE_INTERLEAVED
            | CAS_LATENCY_2
            | WRITEBURST_MODE_PROGRAMMED;

        const CONFIG: SdramConfiguration = SdramConfiguration {
            column_bits: 10,
            row_bits: 13,
            memory_data_width: 16,
            internal_banks: 4,
            cas_latency: 2,
            write_protection: false,
            read_burst: true,
            read_pipe_delay_cycles: 1, // 6 ns access time over 10 ns clock period -> 1 cycle (round up)
        };

        const TIMING: SdramTiming = SdramTiming {
            startup_delay_ns: 100_000,    // 100 us
            max_sd_clock_hz: 100_000_000, // 100 MHz
            refresh_period_ns: 7_813,     // 64 ms / 8192 rows
            mode_register_to_active: 1,   // tMRD = 10 ns
            exit_self_refresh: 6,         // tXSR = 60 ns
            active_to_precharge: 4,       // tRAS = 40 ns
            row_cycle: 6,                 // tRC  = 55 ns
            row_precharge: 2,             // tRP  = 15 ns
            row_to_column: 2,             // tRCD = 15 ns
        };
    }
}
