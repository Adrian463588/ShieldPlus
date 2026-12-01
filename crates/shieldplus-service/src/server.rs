use std::{
    sync::{Arc, atomic::Ordering},
    thread::{self, JoinHandle},
    time::Duration,
};

use shieldplus_contracts::{
    ipc::{
        IPC_PROTOCOL_VERSION, PipeRequest, PipeResponse, ServiceOperation, ServiceReply,
        decode_pipe_request, decode_pipe_response,
    },
    scan::{ApiError, ApiErrorCode},
};
use shieldplus_windows::pipe::{
    CallerIdentity, PipeStream, bind_pipe_instance, connect_pipe, wait_pipe_client,
};
use uuid::Uuid;

use crate::{
    config::{ServiceConfig, ServiceRuntimeMode},
    handlers::dispatch_operation,
    monitors::{apply_monitoring_state, spawn_background_loops},
    state::ServiceContext,
};

/// Live multi-threaded Windows named-pipe host and background security monitor coordinator.
pub struct ServiceHost {
    pub ctx: Arc<ServiceContext>,
    accept_handle: Option<JoinHandle<()>>,
    background_handles: Vec<JoinHandle<()>>,
}

impl ServiceHost {
    /// Starts storage, crash recovery, bundled verification, background loops, and synchronous pipe bind.
    ///
    /// # Errors
    /// Returns a descriptive error string when initialization or pipe binding fails.
    pub fn start(config: ServiceConfig) -> Result<Self, String> {
        let ctx = Arc::new(ServiceContext::open(config)?);
        let allow_auth = ctx.config.mode == ServiceRuntimeMode::ScmService;
        let initial_pipe = bind_pipe_instance(&ctx.config.pipe_name, allow_auth, true)
            .map_err(|err| format!("Failed binding named pipe {}: {err}", ctx.config.pipe_name))?;

        if let Ok(settings) = ctx.storage.get_settings()
            && settings.monitoring_enabled
        {
            apply_monitoring_state(&ctx, true, Vec::new());
        }

        let background_handles = spawn_background_loops(&ctx);
        let accept_ctx = Arc::clone(&ctx);
        let accept_handle = thread::Builder::new()
            .name("pipe-accept".to_owned())
            .spawn(move || accept_loop(&accept_ctx, initial_pipe))
            .map_err(|e| format!("Failed starting pipe listener thread: {e}"))?;

        Ok(Self {
            ctx,
            accept_handle: Some(accept_handle),
            background_handles,
        })
    }

    /// Gracefully signals all background monitors and the named-pipe accept loop to terminate.
    pub fn shutdown(&mut self) {
        self.ctx.shutdown.store(true, Ordering::Relaxed);
        self.ctx.set_watchers(None);
        let _ = connect_pipe(&self.ctx.config.pipe_name, Duration::from_millis(120));

        if let Some(handle) = self.accept_handle.take() {
            let _ = handle.join();
        }
        for handle in self.background_handles.drain(..) {
            let _ = handle.join();
        }
    }
}

impl Drop for ServiceHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn accept_loop(ctx: &Arc<ServiceContext>, first_bound: PipeStream) {
    let allow_auth = ctx.config.mode == ServiceRuntimeMode::ScmService;
    let mut next_bound = Some(first_bound);

    while !ctx.shutdown.load(Ordering::Relaxed) {
        let bound = match next_bound.take() {
            Some(stream) => stream,
            None => match bind_pipe_instance(&ctx.config.pipe_name, allow_auth, false) {
                Ok(stream) => stream,
                Err(err) => {
                    ctx.record_error(&format!("Named pipe bind failed: {err}"));
                    thread::sleep(Duration::from_millis(50));
                    continue;
                }
            },
        };

        // Pre-bind the follow-up listener slot before handling/closing clients where feasible.
        match wait_pipe_client(bound) {
            Ok((stream, caller)) => {
                if ctx.shutdown.load(Ordering::Relaxed) {
                    break;
                }
                next_bound = bind_pipe_instance(&ctx.config.pipe_name, allow_auth, false).ok();
                let worker_ctx = Arc::clone(ctx);
                let _ = thread::Builder::new()
                    .name("pipe-client".to_owned())
                    .spawn(move || handle_client_connection(&worker_ctx, stream, &caller));
            }
            Err(err) => {
                if ctx.shutdown.load(Ordering::Relaxed) {
                    break;
                }
                ctx.record_error(&format!("Named pipe accept failed: {err}"));
                thread::sleep(Duration::from_millis(25));
            }
        }
    }
}

fn handle_client_connection(
    ctx: &Arc<ServiceContext>,
    mut stream: PipeStream,
    caller: &CallerIdentity,
) {
    while !ctx.shutdown.load(Ordering::Relaxed) {
        let Ok(raw_payload) = stream.read_frame() else {
            break;
        };
        let response = match decode_pipe_request(&raw_payload) {
            Ok(req) => PipeResponse {
                protocol_version: IPC_PROTOCOL_VERSION,
                request_id: req.request_id,
                result: dispatch_operation(ctx, caller, req.operation),
            },
            Err(err) => PipeResponse {
                protocol_version: IPC_PROTOCOL_VERSION,
                request_id: "invalid".to_owned(),
                result: Err(err),
            },
        };
        let Ok(bytes) = serde_json::to_vec(&response) else {
            break;
        };
        if stream.write_frame(&bytes).is_err() {
            break;
        }
    }
}

/// Sends one typed `ServiceOperation` over a local Win32 named pipe and awaits the reply.
///
/// # Errors
/// Returns `ApiError` if connecting, encoding, sending, or decoding fails or service rejects request.
pub fn call_pipe_operation(
    pipe_name: &str,
    timeout: Duration,
    operation: ServiceOperation,
) -> Result<ServiceReply, ApiError> {
    let mut stream = connect_pipe(pipe_name, timeout).map_err(|err| ApiError {
        code: ApiErrorCode::EngineUnavailable,
        message: format!("Unable to connect to ShieldPlus service pipe: {err}"),
    })?;
    let request = PipeRequest {
        protocol_version: IPC_PROTOCOL_VERSION,
        request_id: Uuid::new_v4().to_string(),
        operation,
    };
    let encoded = serde_json::to_vec(&request).map_err(|err| ApiError {
        code: ApiErrorCode::Internal,
        message: format!("Failed serializing IPC request: {err}"),
    })?;
    stream.write_frame(&encoded).map_err(|err| ApiError {
        code: ApiErrorCode::Internal,
        message: format!("Failed writing IPC request: {err}"),
    })?;
    let raw_reply = stream.read_frame().map_err(|err| ApiError {
        code: ApiErrorCode::Internal,
        message: format!("Failed reading IPC response: {err}"),
    })?;
    let response = decode_pipe_response(&raw_reply)?;
    response.result
}
