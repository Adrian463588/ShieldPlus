# Windows Security Service Status

Status: NOT IMPLEMENTED. E00-F03 and service-dependent Sprint 2 features remain blocked.

There is no SCM service binary, installer lifecycle, restricted service identity, health heartbeat, shutdown handling, restart policy, worker supervision, sleep/resume handling, or persistent background job owner. Closing the Tauri window therefore cannot be used to claim that monitoring continues.

The proposed local IPC is a Windows named pipe with an explicit DACL, remote-client rejection, bounded messages, caller identity derived from the OS token, per-operation authorization, and fail-closed impersonation. Microsoft documents PIPE_REJECT_REMOTE_CLIENTS and warns that failed ImpersonateNamedPipeClient calls leave the caller in the server process identity; privileged work must stop if impersonation fails. No such pipe exists in this workspace.

References:
- https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-createnamedpipew
- https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-impersonatenamedpipeclient

No service was installed or modified on the development host.
