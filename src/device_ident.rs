use chrono::{NaiveDate, Utc};

/// Device identification array indices as defined in the bootloader
#[derive(Debug, Clone, Copy)]
pub enum DeviceIdentIdx {
    VendorId = 0,
    ProductId = 1,
    ProductionDate = 2,
    Unused = 3,
}

/// Device identification data structure
#[derive(Debug, Clone)]
pub struct DeviceIdent {
    pub vendor_id: u32,
    pub product_id: u32,
    pub production_date: u32,
    pub unused: u32,
}

impl DeviceIdent {
    /// Creates a new DeviceIdent with current production date
    pub fn new(vendor_id: u32, product_id: u32) -> Self {
        Self {
            vendor_id,
            product_id,
            production_date: Self::calculate_production_date(),
            unused: 0xFFFFFFFF,
        }
    }

    /// Creates DeviceIdent from raw u32 array
    pub fn from_array(data: [u32; 4]) -> Self {
        Self {
            vendor_id: data[DeviceIdentIdx::VendorId as usize],
            product_id: data[DeviceIdentIdx::ProductId as usize],
            production_date: data[DeviceIdentIdx::ProductionDate as usize],
            unused: data[DeviceIdentIdx::Unused as usize],
        }
    }

    /// Converts DeviceIdent to u32 array for ELF modification
    pub fn to_array(&self) -> [u32; 4] {
        [
            self.vendor_id,
            self.product_id,
            self.production_date,
            self.unused,
        ]
    }

    /// Checks if the device identification is already programmed (not all 0xFFFFFFFF)
    pub fn is_programmed(&self) -> bool {
        self.vendor_id != 0xFFFFFFFF
            || self.product_id != 0xFFFFFFFF
            || self.production_date != 0xFFFFFFFF
    }

    /// Calculate production date as seconds since 01.01.2020
    fn calculate_production_date() -> u32 {
        let reference_date = NaiveDate::from_ymd_opt(2020, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc();

        let now = Utc::now();
        let duration = now.signed_duration_since(reference_date);

        // Return seconds as u32, clamping to max value if overflow
        duration.num_seconds().max(0) as u32
    }

    /// Get human-readable production date
    pub fn production_date_string(&self) -> String {
        let reference_date = NaiveDate::from_ymd_opt(2020, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc();

        let production_date =
            reference_date + chrono::Duration::seconds(self.production_date as i64);
        production_date.format("%Y-%m-%d %H:%M:%S UTC").to_string()
    }
}

impl std::fmt::Display for DeviceIdent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Device Identification:\n  Vendor ID: 0x{:08X}\n  Product ID: 0x{:08X}\n  Production Date: {} ({})\n  Unused: 0x{:08X}",
            self.vendor_id,
            self.product_id,
            self.production_date,
            self.production_date_string(),
            self.unused
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_device_ident_creation() {
        let ident = DeviceIdent::new(0x12345678, 0x87654321);
        assert_eq!(ident.vendor_id, 0x12345678);
        assert_eq!(ident.product_id, 0x87654321);
        assert_eq!(ident.unused, 0xFFFFFFFF);
        assert!(ident.production_date > 0);
    }

    #[test]
    fn test_from_array() {
        let data = [0x12345678, 0x87654321, 12345, 0xFFFFFFFF];
        let ident = DeviceIdent::from_array(data);
        assert_eq!(ident.vendor_id, 0x12345678);
        assert_eq!(ident.product_id, 0x87654321);
        assert_eq!(ident.production_date, 12345);
        assert_eq!(ident.unused, 0xFFFFFFFF);
    }

    #[test]
    fn test_is_programmed() {
        let unprogrammed =
            DeviceIdent::from_array([0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF]);
        assert!(!unprogrammed.is_programmed());

        let programmed = DeviceIdent::from_array([0x12345678, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF]);
        assert!(programmed.is_programmed());
    }

    #[test]
    fn test_to_array() {
        let ident = DeviceIdent {
            vendor_id: 0x12345678,
            product_id: 0x87654321,
            production_date: 12345,
            unused: 0xFFFFFFFF,
        };
        let array = ident.to_array();
        assert_eq!(array, [0x12345678, 0x87654321, 12345, 0xFFFFFFFF]);
    }
}
