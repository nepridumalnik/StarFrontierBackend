use crate::db::DbPool;

use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status};
use uuid::Uuid;

use super::pb;

use pb::spacecraft::star_frontier_server::StarFrontier;
pub use pb::spacecraft::star_frontier_server::StarFrontierServer;
use pb::spacecraft::{
    GetTestUserRequest, GetTestUserResponse, GetUserPositionRequest, GetUserPositionResponse,
    SetUserPositionRequest, SetUserPositionResponse,
};

#[derive(Clone)]
pub struct StarFrontierService {
    pool: DbPool,
}

impl StarFrontierService {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    async fn get_client(&self) -> Result<deadpool_postgres::Client, Status> {
        self.pool.get().await.map_err(|err| {
            Status::unavailable(format!("Failed to get DB connection from pool: {err}"))
        })
    }

    async fn fetch_test_user(&self) -> Result<pb::users::User, Status> {
        let client = self.get_client().await?;
        let row = client
            .query_opt(
                "SELECT id, COALESCE(display_name, username) AS display_name
                 FROM users
                 ORDER BY id
                 LIMIT 1",
                &[],
            )
            .await
            .map_err(map_db_err)?;

        let row = row.ok_or_else(|| Status::not_found("test user not found"))?;
        Ok(pb::users::User {
            id: row.get::<_, i64>("id") as u64,
            name: row.get("display_name"),
        })
    }

    async fn fetch_position(
        &self,
        user_id: u64,
    ) -> Result<Option<pb::users::WorldPosition>, Status> {
        let client = self.get_client().await?;
        let row = client
            .query_opt(
                "SELECT w.id AS world_id, up.pos_x, up.pos_y
                 FROM user_positions up
                 JOIN worlds w ON up.world_id = w.id
                 WHERE up.user_id = $1",
                &[&(user_id as i64)],
            )
            .await
            .map_err(map_db_err)?;

        Ok(row.map(|row| pb::users::WorldPosition {
            world_id: row.get::<_, Uuid>("world_id").to_string(),
            coords: Some(pb::users::Coordinates {
                x: row.get::<_, f64>("pos_x") as f32,
                y: row.get::<_, f64>("pos_y") as f32,
            }),
        }))
    }

    async fn upsert_position(&self, payload: SetUserPositionRequest) -> Result<(), Status> {
        let new_pos = payload
            .new_pos
            .ok_or_else(|| Status::invalid_argument("new_pos is required"))?;
        let coords = new_pos
            .coords
            .ok_or_else(|| Status::invalid_argument("coords are required"))?;
        let world_id = Uuid::parse_str(&new_pos.world_id)
            .map_err(|err| Status::invalid_argument(format!("invalid world_id: {err}")))?;

        let client = self.get_client().await?;
        client
            .execute(
                "INSERT INTO user_positions (user_id, world_id, pos_x, pos_y, updated_at)
                 VALUES ($1, $2, $3, $4, NOW())
                 ON CONFLICT (user_id) DO UPDATE
                 SET world_id = EXCLUDED.world_id,
                     pos_x = EXCLUDED.pos_x,
                     pos_y = EXCLUDED.pos_y,
                     updated_at = NOW()",
                &[
                    &(payload.user_id as i64),
                    &world_id,
                    &(coords.x as f64),
                    &(coords.y as f64),
                ],
            )
            .await
            .map_err(map_db_err)?;

        Ok(())
    }
}

#[tonic::async_trait]
impl StarFrontier for StarFrontierService {
    type GetUserPositionStream = ReceiverStream<Result<GetUserPositionResponse, Status>>;
    type StreamUserPositionStream = ReceiverStream<Result<GetUserPositionResponse, Status>>;

    async fn get_test_user(
        &self,
        _request: Request<GetTestUserRequest>,
    ) -> Result<Response<GetTestUserResponse>, Status> {
        let user = self.fetch_test_user().await?;
        Ok(Response::new(GetTestUserResponse { user: Some(user) }))
    }

    async fn get_user_position(
        &self,
        request: Request<GetUserPositionRequest>,
    ) -> Result<Response<Self::GetUserPositionStream>, Status> {
        let position = self.fetch_position(request.into_inner().user_id).await?;

        let (tx, rx) = mpsc::channel(1);
        let send_result = match position {
            Some(position) => {
                tx.send(Ok(GetUserPositionResponse {
                    position: Some(position),
                }))
                .await
            }
            None => {
                tx.send(Err(Status::not_found("user position not found")))
                    .await
            }
        };

        if send_result.is_err() {
            return Err(Status::internal("failed to enqueue user position"));
        }

        Ok(Response::new(ReceiverStream::new(rx)))
    }

    async fn set_user_position(
        &self,
        request: Request<tonic::Streaming<SetUserPositionRequest>>,
    ) -> Result<Response<SetUserPositionResponse>, Status> {
        let mut stream = request.into_inner();
        let mut updated = false;

        while let Some(payload) = stream.message().await? {
            self.upsert_position(payload).await?;
            updated = true;
        }

        Ok(Response::new(SetUserPositionResponse { success: updated }))
    }

    async fn stream_user_position(
        &self,
        request: Request<tonic::Streaming<SetUserPositionRequest>>,
    ) -> Result<Response<Self::StreamUserPositionStream>, Status> {
        let mut stream = request.into_inner();
        let (tx, rx) = mpsc::channel(4);
        let service = self.clone();

        tokio::spawn(async move {
            loop {
                match stream.message().await {
                    Ok(Some(payload)) => {
                        if let Err(err) = service.upsert_position(payload.clone()).await {
                            if tx.send(Err(err)).await.is_err() {
                                break;
                            }
                            continue;
                        }

                        let new_position = payload
                            .new_pos
                            .and_then(|p| p.coords.map(|coords| (p.world_id, coords)));

                        let coords = match new_position {
                            Some((world_id, coords)) => pb::users::WorldPosition {
                                world_id,
                                coords: Some(pb::users::Coordinates {
                                    x: coords.x,
                                    y: coords.y,
                                }),
                            },
                            None => {
                                if tx
                                    .send(Err(Status::invalid_argument(
                                        "new_pos with coords is required",
                                    )))
                                    .await
                                    .is_err()
                                {
                                    break;
                                }
                                continue;
                            }
                        };

                        let response = GetUserPositionResponse {
                            position: Some(coords),
                        };

                        if tx.send(Ok(response)).await.is_err() {
                            break;
                        }
                    }
                    Ok(None) => break,
                    Err(status) => {
                        let _ = tx.send(Err(status)).await;
                        break;
                    }
                }
            }
        });

        Ok(Response::new(ReceiverStream::new(rx)))
    }
}

fn map_db_err(err: tokio_postgres::Error) -> Status {
    Status::internal(format!("database error: {err}"))
}
