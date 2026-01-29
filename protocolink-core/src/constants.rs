#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bps_not_used() {
        assert_eq!(BPS_NOT_USED, 0);
    }

    #[test]
    fn test_permit_expiration() {
        assert_eq!(PERMIT_EXPIRATION, 2_592_000);
    }

    #[test]
    fn test_permit_sig_deadline() {
        assert_eq!(PERMIT_SIG_DEADLINE, 86_400);
    }
}
