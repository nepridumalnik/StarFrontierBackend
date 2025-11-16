use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status};

use super::pb;

use pb::spacecraft::star_frontier_server::StarFrontier;
pub use pb::spacecraft::star_frontier_server::StarFrontierServer;
use pb::spacecraft::{
    GetTestUserRequest, GetTestUserResponse, GetUserPositionRequest, GetUserPositionResponse,
    SetUserPositionRequest, SetUserPositionResponse,
};

#[derive(Debug, Default)]
pub struct StarFrontierService;

impl StarFrontierService {
    fn ok_position() -> pb::users::WorldPosition {
        pb::users::WorldPosition {
            world_id: "ok-world".to_string(),
            coords: Some(pb::users::Coordinates { x: 0.0, y: 0.0 }),
        }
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
        let response = GetTestUserResponse {
            user: Some(pb::users::User {
                id: 0,
                name: "Ok".to_string(),
            }),
        };
        Ok(Response::new(response))
    }

    async fn get_user_position(
        &self,
        _request: Request<GetUserPositionRequest>,
    ) -> Result<Response<Self::GetUserPositionStream>, Status> {
        let (tx, rx) = mpsc::channel(1);
        let _ = tx
            .send(Ok(GetUserPositionResponse {
                position: Some(Self::ok_position()),
            }))
            .await;
        Ok(Response::new(ReceiverStream::new(rx)))
    }

    async fn set_user_position(
        &self,
        request: Request<tonic::Streaming<SetUserPositionRequest>>,
    ) -> Result<Response<SetUserPositionResponse>, Status> {
        let mut stream = request.into_inner();
        while let Some(_incoming) = stream.message().await? {
            // Drain stream; respond after loop.
        }
        Ok(Response::new(SetUserPositionResponse { success: true }))
    }

    async fn stream_user_position(
        &self,
        request: Request<tonic::Streaming<SetUserPositionRequest>>,
    ) -> Result<Response<Self::StreamUserPositionStream>, Status> {
        let mut stream = request.into_inner();
        let (tx, rx) = mpsc::channel(4);

        tokio::spawn(async move {
            loop {
                match stream.message().await {
                    Ok(Some(_request)) => {
                        let response = GetUserPositionResponse {
                            position: Some(StarFrontierService::ok_position()),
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
