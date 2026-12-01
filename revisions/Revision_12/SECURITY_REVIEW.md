# Service boundary review

The desktop requests local SCM connect and service status query only. The caller's existing Windows token and the service object's security descriptor govern access. The runtime status response carries no PID, credentials or privileged data, and the desktop receives no start, stop or configuration permission through the app.

The temporary install uses an absolute executable path under Program Files, a service name reserved to the project, LocalService and a restricted service SID. The fixture refuses an existing service or staging directory. The test terminates only the PID returned by SCM for the registration created by the test. The registered failure policy contains only restart and no-action entries. No worker, child process, network listener or vault is activated by the service.

Remaining review includes production installer ACLs and service privileges, read access under an ordinary user, caller identity on the future named pipe, job state recovery, reboot, sleep and resume. The CI fixture configures the service account. Verifying the effective token under a native Windows 11 deployment is still required.

References: [Microsoft SCM access rights](https://learn.microsoft.com/en-us/windows/win32/services/service-security-and-access-rights), [Microsoft LocalService account](https://learn.microsoft.com/en-us/windows/win32/services/localservice-account), [windows-service-rs](https://github.com/mullvad/windows-service-rs).
