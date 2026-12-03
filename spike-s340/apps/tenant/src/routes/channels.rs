use laravel::auth::Authenticated;
use laravel::broadcast::Channels;
use laravel::routing::Params;

use crate::users::User;

pub fn routes(channel: &mut Channels) {
    channel.private("tenant-epoch.{tenant}", tenant_epoch);
}

async fn tenant_epoch(Params(tenant): Params<u64>, _user: Authenticated<User>) -> bool {
    tenant == 1
}
