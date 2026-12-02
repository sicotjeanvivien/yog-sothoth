/// A TVL by token and a vesting calendar before their first reading.
pub(crate) struct NoReading;

#[async_trait::async_trait]
impl yog_core::domain::TokenTvlLookup for NoReading {
    async fn list(
        &self,
        _: yog_core::domain::Protocol,
        _: yog_core::domain::TokenTvlOrder,
        _: Option<yog_core::domain::TokenTvlCursor>,
        _: i64,
    ) -> yog_core::RepositoryResult<Option<yog_core::domain::TokenTvlPage>> {
        Ok(None)
    }
}

#[async_trait::async_trait]
impl yog_core::domain::VestingUnlockLookup for NoReading {
    async fn list(
        &self,
        _: yog_core::domain::Protocol,
        _: yog_core::domain::Window,
        _: yog_core::domain::VestingUnlockOrder,
        _: Option<yog_core::domain::VestingUnlockCursor>,
        _: i64,
    ) -> yog_core::RepositoryResult<Option<yog_core::domain::VestingUnlockPage>> {
        Ok(None)
    }
}
