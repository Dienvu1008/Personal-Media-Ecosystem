# Platform Capability Matrix

| Field | Value |
|---|---|
| Title | Platform Capability Matrix |
| Status | Draft |
| Version | 0.1.1 |
| Last updated | 2026-11-30 |
| Linked requirements | [R5](../../.kiro/specs/personal-media-ecosystem/requirements.md) (5.1, 5.2, 5.3, 5.4, 5.5), [R4](../../.kiro/specs/personal-media-ecosystem/requirements.md) (4.6, 4.7, 4.10) |

This document records what Android, iOS, Windows, macOS, Linux and NAS platforms allow for the capabilities the Ecosystem plans: discovering and reading media, running work in the background, reaching files, using the network, holding permissions, being woken and managing power. It follows [research-conventions.md](./research-conventions.md) for claim labels and sources and [CONVENTIONS.md](../CONVENTIONS.md) for headers and links. Research_Sources are cited by `RS-NNN` and defined in the [source register](./research-conventions.md#6-source-register).

## 1. Scope, status values and reading rules

### 1.1 Scope

| Platform | APIs and mechanisms covered |
|---|---|
| Android | MediaStore, Storage Access Framework (SAF), photo picker, WorkManager, Doze and App Standby, foreground-service time limits, Firebase Cloud Messaging (FCM). |
| iOS | PhotoKit (`PHPhotoLibrary` and related classes), BackgroundTasks, background `URLSession`, background push notifications. |
| Windows | Packaged-app file-access capabilities, Task Scheduler, `SetThreadExecutionState`, Windows Push Notification Services (WNS). |
| macOS | PhotoKit on macOS, App Sandbox, `NSBackgroundActivityScheduler`, `SMAppService`, `ProcessInfo` activities. |
| Linux | systemd timers, inotify, Flatpak sandbox and portals, Wake-on-LAN. |
| NAS | A NAS is treated as a Linux-based always-on host. Evidence comes from the NAS products already researched (OpenMediaVault, Unraid; TrueNAS pages were unavailable). The platform has no inherent authority; roles come only from Policy ([R2](../../.kiro/specs/personal-media-ecosystem/requirements.md), criterion 3). |

The matrix covers the seven dimensions required by 5.2: media access, background execution, file-system access, networking, storage-permission model, push or wake mechanisms and power constraints.

### 1.2 Status values (5.4)

| Status | Meaning in this document |
|---|---|
| supported | The platform offers the capability with no documented restriction that blocks the Ecosystem's planned use. Conditions are named in the cell. |
| partially supported | The platform offers the capability with a documented limit, a user-controlled restriction or a missing sub-capability that changes how the Ecosystem must use it. A fallback is recorded in the cell and in [section 5](#5-fallbacks-and-platform-specific-limitations). |
| unsupported | The platform does not offer the capability, or documents that it cannot be done. A fallback or limitation is recorded in section 5. |
| unverified | No source read confirms or rules out the capability. A `UC-NNN` entry exists in the [unverified-claims index](../10-validation/unverified-claims-index.md). |

A cell status is the status of the dimension as a whole for the platform. A status is a judgment about feasibility for the Ecosystem. It is labelled Inferred from the claims in the cell, and the cell lists the claims and sources that support it. Claim labels inside cells follow research-conventions section 1. Where a platform page does not distinguish operating-system versions, the cell says so.

### 1.3 Source coverage

Most sources are vendor documentation. The Apple documentation pages returned no readable content as HTML, so the page text was read through the same page's JSON data endpoint under `https://developer.apple.com/tutorials/data/documentation/`. The register records this for each Apple source. The Firebase Cloud Messaging client page (RS-636) and a Synology power-management page (RS-637) returned no usable content. Claims that depend only on them are Unverified. The macOS push cell (3.6) and the NAS power cells (3.6, 3.7) cite other sources read on 2026-11-30 (RS-900 to RS-904).

## 2. Summary grid

Each cell gives the status only. Evidence, sources and fallbacks are in section 3.

| Dimension | Android | iOS | Windows | macOS | Linux | NAS |
|---|---|---|---|---|---|---|
| Media access ([3.1](#31-media-access)) | partially supported | partially supported | supported | supported | supported | supported |
| Background execution ([3.2](#32-background-execution)) | partially supported | partially supported | supported | supported | supported | supported |
| File-system access ([3.3](#33-file-system-access)) | partially supported | partially supported | supported | supported | supported | supported |
| Networking ([3.4](#34-networking)) | partially supported | partially supported | supported | supported | supported | partially supported |
| Storage-permission model ([3.5](#35-storage-permission-model)) | partially supported | partially supported | partially supported | supported | supported | supported |
| Push or wake mechanisms ([3.6](#36-push-and-wake-mechanisms)) | partially supported | partially supported | partially supported | partially supported | partially supported | partially supported |
| Power constraints ([3.7](#37-power-constraints)) | partially supported | partially supported | supported | supported | supported | partially supported |

Planned capabilities that are unsupported on a platform are listed in [section 5.1](#51-capability-level-feasibility).

## 3. Capability tables

Every table has the columns Platform, Status, Finding, Research_Source and Fallback or limitation. The Research_Source column lists the sources that the claims in the Finding column cite.

### 3.1 Media access

| Platform | Status | Finding | Research_Source | Fallback or limitation |
|---|---|---|---|---|
| Android | partially supported | MediaStore is an indexed view of media on external storage volumes that the system scans automatically. [Documented: RS-600] With scoped storage, the `MediaStore.Files` collection shows only the photos, videos and audio that the app created. [Documented: RS-600] Reading images and videos that other apps created needs `READ_MEDIA_IMAGES` and `READ_MEDIA_VIDEO`, which are restricted to specific use cases under Google Play policy. The documentation recommends the photo picker instead. [Documented: RS-600] Unredacted EXIF location needs `ACCESS_MEDIA_LOCATION` granted at runtime, and the app is not guaranteed access. [Documented: RS-600] The media store version can be checked to detect changes to the cached index. [Documented: RS-600] The photo picker needs no media permission and runs on Android 11 or higher with updatable system components, with a backport through Google Play services for Android 4.4 to 10 and for Android Go 11 and 12. [Documented: RS-601] | RS-600, RS-601 | Background discovery of the whole library depends on a Play-policy-restricted permission. Fallbacks: the user picks media with the photo picker (user-driven, bounded selection) or grants a folder through SAF (see 3.3). Whether Play policy approves full-library backup is not confirmed. [Unverified: UC-610] |
| iOS | partially supported | `PHPhotoLibrary` represents the whole library, including assets stored in iCloud Photos, and reports changes since a previous state. [Documented: RS-613] `fetchPersistentChanges(since:)` returns the changes since a token, from iOS 16. [Documented: RS-615] `PHAssetResourceManager` gives direct access to the data resources behind an asset, for example the original and the edited versions. [Documented: RS-626] A request for an image that is not on the device does not download it from iCloud unless network access is enabled, and the default is off. [Documented: RS-616] A user can authorize limited library access. [Documented: RS-614] | RS-613, RS-614, RS-615, RS-616, RS-626 | Full, change-tracked discovery needs the user to grant full access. With limited access the Ecosystem sees only the selected assets. Originals that are only in iCloud must be downloaded with network access enabled before ingestion. The Device records which assets it could not read (see 5.2). |
| Windows | supported | A packaged app can reach the Pictures and Videos libraries with the `picturesLibrary` and `videosLibrary` capabilities, or all files the user can access with the restricted `broadFileSystemAccess` capability. [Documented: RS-627] How an unpackaged desktop app reaches the same folders is not covered by the page read. [Unverified: UC-601] | RS-627 | Packaged apps that use `broadFileSystemAccess` need extra Store justification and depend on a user setting (see 3.5). |
| macOS | supported | PhotoKit's `PHPhotoLibrary` is available from macOS 10.13, `PHAssetResourceManager` from macOS 10.15 and `fetchPersistentChanges(since:)` from macOS 13. [Documented: RS-613, RS-626, RS-615, platform metadata of each page] The usage-description key is required if an app reads or writes the photo library. [Documented: RS-623] | RS-613, RS-615, RS-623, RS-626 | Files outside the Photos library are reached through the file system (see 3.3). |
| Linux | supported | A Flatpak application has no access to host files except its own directories unless permissions are granted, and portals provide a file chooser that grants access to the chosen file. [Documented: RS-633] The sources read describe no media-library API or index on Linux, so media is reached as ordinary files. [Inferred: from RS-633, which names file access and portals and lists no media index.] | RS-633 | Discovery is by directory scan plus inotify or a periodic rescan (see 3.3). |
| NAS | supported | OpenMediaVault organizes data as shared folders on mounted file systems. [Documented: RS-214] Unraid describes drives, an array and shares. [Documented: RS-216, as a vendor statement] Neither describes a media-library API. [Inferred: from RS-214 and RS-216, which list volumes, shares and services and no content model.] | RS-214, RS-216 | A NAS holds media as files. A Hub service on the NAS reads the Library from its own file system. |

### 3.2 Background execution

| Platform | Status | Finding | Research_Source | Fallback or limitation |
|---|---|---|---|---|
| Android | partially supported | WorkManager runs persistent work that survives app restarts and device reboots, and distinguishes immediate, long-running and deferrable work. [Documented: RS-604] Long-running work calls `setForeground()` and may run longer than 10 minutes. [Documented: RS-604] The minimum repeat interval of periodic work is 15 minutes. [Documented: RS-605] Periodic work with unmet constraints is delayed or skipped for that interval. [Documented: RS-605] Constraints include unmetered network, charging, device idle, battery not low and storage not low. [Documented: RS-605] Work that loses a constraint while running is stopped and retried. [Documented: RS-605] While a device is in Doze, WorkManager tasks do not run because WorkManager uses JobScheduler. [Documented: RS-606] On apps that target Android 15 or higher, `dataSync` and `mediaProcessing` foreground services may run 6 hours in a 24-hour period while the app is in the background, tracked separately per type. [Documented: RS-607] | RS-604, RS-605, RS-606, RS-607 | Work has no guaranteed start time. The Ecosystem relies on resumable chunked transfer (task 7.2) and treats every run as interruptible. User-initiated large transfers start while the app is in the foreground so that the full 6-hour foreground-service allowance applies. [Documented: RS-607] |
| iOS | partially supported | The system decides when to launch a background refresh task and gives it up to 30 seconds. [Documented: RS-608] Processing tasks can run for minutes, run only when the device is idle, and are terminated when the user starts using the device. [Documented: RS-610] At most 1 refresh task and 10 processing tasks can be scheduled at once. [Documented: RS-609] A background `URLSession` hands transfers to a separate process, and transfers continue when the app is suspended. [Documented: RS-617] If the user force-quits the app, the system cancels the session's background transfers and does not relaunch the app. [Documented: RS-617] `BGContinuedProcessingTaskRequest` (iOS 26) must be submitted from the foreground as the result of a person's action. [Documented: RS-612] The numeric runtime or launch frequency of processing tasks is not stated in the pages read. [Unverified: UC-603] | RS-608, RS-609, RS-610, RS-612, RS-617 | An always-on background daemon is not available (see 5.1). The Ecosystem uses user-opened sessions for bulk ingestion, background `URLSession` transfers for resumable uploads, and processing tasks on charge as opportunistic extra work. |
| Windows | supported | Task Scheduler runs a task at a scheduled time and can wake the computer for it (`WakeToRun`). [Documented: RS-629] Limits on an always-on Windows service or a packaged app's background activity are not covered by the pages read. [Unverified: UC-601] | RS-629 | Use a scheduled task or a service for Hub or Device agent work. |
| macOS | supported | `NSBackgroundActivityScheduler` schedules deferrable work and lets the system choose a time from energy use, thermal conditions and CPU load. It is suited to activities at intervals of 10 minutes or more. [Documented: RS-620] A running activity can ask whether it should defer, for example when the Mac moves to battery power. [Documented: RS-620] `SMAppService` registers login items, launch agents and launch daemons from macOS 13. [Documented: RS-622] The BackgroundTasks processing task is listed for iOS, iPadOS, Mac Catalyst, tvOS and visionOS, and not for macOS. [Documented: RS-610] | RS-610, RS-620, RS-622 | Use a launch agent or daemon registered through `SMAppService` for an always-on agent. Use `NSBackgroundActivityScheduler` for deferrable work. |
| Linux | supported | A systemd timer supports calendar and monotonic triggers. `Persistent=true` runs a missed calendar run after downtime, and `AccuracySec=` defaults to 1 minute. [Documented: RS-631] | RS-631 | Use a systemd service for the agent and timers for periodic jobs. |
| NAS | supported | OpenMediaVault integrates scheduled tasks and scheduled rsync jobs. [Documented: RS-214] Unraid installs plugins and Docker containers from Community Applications. [Documented: RS-215, as a vendor statement] Whether other NAS products host container or plugin services for a Hub is not confirmed. [Unverified: UC-608] | RS-214, RS-215 | Run Hub services as a container or plugin where available, otherwise as a scheduled job. |

### 3.3 File-system access

| Platform | Status | Finding | Research_Source | Fallback or limitation |
|---|---|---|---|---|
| Android | partially supported | With SAF, `ACTION_OPEN_DOCUMENT_TREE` grants access to a directory tree that the user selects. [Documented: RS-603] On Android 11 or higher it cannot select the root of the internal storage volume, the root of a reliable SD card, or the `Download` directory. [Documented: RS-603] On Android 11 or higher it cannot select files in `Android/data/` or `Android/obb/`. [Documented: RS-603] Iterating a large number of files in a granted tree can reduce performance. [Documented: RS-603] A persisted grant is lost when the document is moved or deleted. [Documented: RS-603] Providers differ in supported operations, so an app reads `COLUMN_FLAGS` per document. [Documented: RS-603] Access to a file obtained from a picker or tree lasts until restart unless the app takes a persistable permission. [Documented: RS-603] `MediaStore.VOLUME_EXTERNAL` is read-only and `VOLUME_EXTERNAL_PRIMARY` can be modified. [Documented: RS-600] | RS-600, RS-602, RS-603 | The Ecosystem cannot assume path-based access or whole-volume access. It reads through content URIs, takes persistable permissions, re-asks the user when a grant is lost, and keeps its own cache in app-specific storage. |
| iOS | partially supported | Photo assets are reached through PhotoKit resources and not through file paths. [Documented: RS-626] Access to files outside the photo library through a document picker or Files provider is not covered by the pages read. [Unverified: UC-609] | RS-626 | Export an asset resource to app-private storage to hash and upload it. Treat non-photo files as out of scope until UC-609 is resolved. |
| Windows | supported | A packaged app reaches Universal Naming Convention (UNC) folders with a combination of network capabilities, and removable devices with `removableStorage` and file type associations. [Documented: RS-627] | RS-627 | Use known-folder capabilities or a picker with the `FutureAccessList` to keep access across runs. [Documented: RS-627] |
| macOS | supported | A sandboxed app is restricted to its container. Folders such as `~/Downloads` and `~/Pictures` need entitlements, and an unauthorized attempt fails with an "Operation not permitted" error. [Documented: RS-621] The user-selected file entitlement gives read-write access to locations that the user chooses in an Open or Save dialog. [Documented: RS-621] | RS-621 | An unsandboxed distribution avoids the container restriction. A sandboxed distribution uses user-selected locations and stores bookmarks. Which distribution channel the Ecosystem uses is not decided here. |
| Linux | supported | The inotify interface limits the memory used for events with `max_queued_events`, `max_user_instances` and `max_user_watches`. Events beyond the queue limit are dropped, and an `IN_Q_OVERFLOW` event is generated. [Documented: RS-632] Identical unread events are coalesced, so inotify cannot reliably count file events. [Documented: RS-632] A Flatpak application sees no host files by default. [Documented: RS-633] Default values of the inotify limits are not stated in the page read. [Unverified: UC-605] | RS-632, RS-633 | Treat inotify as a hint. Run a periodic full or incremental scan to repair missed events. Flatpak distribution needs explicit `--filesystem` permissions or a portal. |
| NAS | supported | OpenMediaVault formats and mounts disks and manages shared folders. [Documented: RS-214] An rsync daemon can expose shared folders. [Documented: RS-214] | RS-214 | Hub storage is local file-system access on the NAS. |

### 3.4 Networking

| Platform | Status | Finding | Research_Source | Fallback or limitation |
|---|---|---|---|---|
| Android | partially supported | WorkManager can require an unmetered network. [Documented: RS-605] In Doze, the system suspends network access for apps until a maintenance window. [Documented: RS-606] In App Standby, idle apps get network access about once a day when the device is idle for long periods and unplugged. [Documented: RS-606] Local-network discovery rules for mobile apps were not researched. [Unverified: UC-611] | RS-605, RS-606 | Transfers run in maintenance windows, while charging, or in a foreground service started by the user. |
| iOS | partially supported | Background `URLSession` supports only HTTP and HTTPS, not custom protocols. [Documented: RS-618] Uploads in a background session must come from a file. [Documented: RS-618] Redirects are always followed. [Documented: RS-618] A rate limiter delays new background transfers that start while the app is in the background, and the delay grows each time the system resumes the app. The delay resets when the user brings the app to the foreground. [Documented: RS-618] A processing task request can require network connectivity. [Documented: RS-611] Local-network permission rules were not researched. [Unverified: UC-611] | RS-611, RS-617, RS-618 | A custom transport (the QUIC or TCP design in UC-005) cannot be used in background sessions. [Inferred: from RS-618, which limits background sessions to HTTP and HTTPS.] The Device uses HTTPS chunked upload in the background and the full transport only in the foreground. |
| Windows | supported | A packaged app declares network capabilities such as `internetClient`, `internetClientServer` and `privateNetworkClientServer`. [Documented: RS-627] Firewall prompts for an inbound listener are not covered. [Unverified: UC-612] | RS-627 | Prefer outbound connections from Devices to the Hub. |
| macOS | supported | A sandboxed app declares outgoing-connection and incoming-connection entitlements. [Documented: RS-621] | RS-621 | Same as Windows. |
| Linux | supported | A Flatpak application has no network access unless `--share=network` is granted. [Documented: RS-633] | RS-633 | Grant network in the manifest. |
| NAS | partially supported | OpenMediaVault provides an rsync server daemon and a firewall panel. [Documented: RS-214] Availability of SMB, NFS and other sharing protocols was not confirmed for the NAS products read. [Unverified: UC-615] | RS-214 | The Hub exposes its own HTTPS interface from a container or service and does not depend on a vendor sharing protocol. |

### 3.5 Storage-permission model

| Platform | Status | Finding | Research_Source | Fallback or limitation |
|---|---|---|---|---|
| Android | partially supported | Requesting both `READ_MEDIA_IMAGES` and `READ_MEDIA_VIDEO` shows one runtime dialog. [Documented: RS-600] `READ_EXTERNAL_STORAGE` is needed on Android 9 or lower, or when the app opts out of scoped storage. [Documented: RS-600] SAF and the photo picker need no system permission, and the user chooses the files. [Documented: RS-603, RS-601] An app that accesses files in `MediaStore.Downloads` that it did not create must use SAF. [Documented: RS-600] "All files access" (`MANAGE_EXTERNAL_STORAGE`) and its Play policy were not read. [Unverified: UC-610] | RS-600, RS-601, RS-603 | The model is user-mediated. The Ecosystem asks for the narrowest grant that serves the Policy and shows the user which grant is missing. |
| iOS | partially supported | Authorization can be limited, and the system automatically prompts the user to select assets, which an Info.plist key can suppress. [Documented: RS-614] A usage-description key is required if the app reads or writes the library. [Documented: RS-623] | RS-614, RS-623 | The Device reports limited access as a state and does not claim a complete Library. |
| Windows | partially supported | `broadFileSystemAccess` is a restricted capability controlled in Settings under Privacy and File system. A user toggle forces the platform to suspend and then terminate the running app. The default was On in the April 2018 update and Off in the October 2018 update. [Documented: RS-627] | RS-627 | The Ecosystem handles a revoked permission as a normal state and does not retry in a loop. |
| macOS | supported | Entitlements state intent, and in most cases the user must still give explicit permission. [Documented: RS-621] A usage description is required for photo-library access. [Documented: RS-623] | RS-621, RS-623 | Not applicable. |
| Linux | supported | Flatpak portals interpret a user's file selection as implicit permission for that file. [Documented: RS-633] Permission checks outside a sandbox follow ordinary file permissions. [Inferred: from RS-633, which describes the restrictions as a property of the sandbox.] | RS-633 | Not applicable. |
| NAS | supported | OpenMediaVault privileges restrict access to shares for network services without changing Unix permissions. [Documented: RS-214] | RS-214 | Not applicable. |

### 3.6 Push and wake mechanisms

| Platform | Status | Finding | Research_Source | Fallback or limitation |
|---|---|---|---|---|
| Android | partially supported | FCM `RemoteNotification` messages are delivered in Doze or App Standby and give the app temporary network access and partial wake locks. [Documented: RS-606] `BackgroundSync` messages for data sync are low priority and may be delayed or throttled. [Documented: RS-606] `setAndAllowWhileIdle()` and `setExactAndAllowWhileIdle()` fire in Doze no more than once per nine minutes per app. [Documented: RS-606] Standard alarms are deferred to the next maintenance window. [Documented: RS-606] FCM delivery behavior beyond RS-606, and delivery without Google services, are not confirmed. [Unverified: UC-606] | RS-606, RS-636 | Treat a push as a hint to start a pull, not as a delivery of data. Use periodic WorkManager work as the baseline. |
| iOS | partially supported | A background push sets `content-available` to 1 with `apns-priority` 5 and `apns-push-type` `background`. The system decides when to launch the app, which then has 30 seconds. [Documented: RS-608] Sending more than three background pushes per hour is rate limited. [Documented: RS-608] Apple advises no more than two or three per hour. [Documented: RS-619] The system does not guarantee delivery, may hold and delay a push, keeps only the newest, and discards it if the app is force-quit. [Documented: RS-619] | RS-608, RS-619 | A push is a hint. Pull on foreground, on background refresh and on processing tasks. |
| Windows | partially supported | WNS channel URIs expire after 30 days. [Documented: RS-630] WNS does not guarantee reliability or latency. [Documented: RS-630] While a device is offline, WNS stores one notification of each of the tile, badge and toast types per channel and no raw notifications. [Documented: RS-630] Battery saver disables the receipt of push notifications unless the user allows it. [Documented: RS-630] Task Scheduler can wake the computer for a task. [Documented: RS-629] | RS-629, RS-630 | Refresh the channel on every run. Poll on a schedule when the Hub is not reachable. Wake-on-LAN support from Windows is not confirmed. [Unverified: UC-613] |
| macOS | partially supported | A macOS app registers with APNs by calling `registerForRemoteNotifications()` (macOS 10.14 or later), and APNs then sends a device token to the app delegate. [Documented: RS-901] The registration article applies to macOS and says an app requests its token on each launch. Registration can fail when the device has no network, APNs is unreachable or the code-signing entitlement is missing. [Documented: RS-900] The delegate method for a received remote notification is called when the app is running. Icon badging is the only notification type for an app that is not running. Delivery is not guaranteed. [Documented: RS-902] A push therefore works as a hint to a running agent and does not start an agent that is not running. [Inferred: from RS-902, which names badging as the only type for non-running apps, and from RS-900, which describes token registration only.] A scheduled wake of a sleeping Mac (for example Power Nap) was not found in the pages read. [Unverified: UC-900] | RS-620, RS-900, RS-901, RS-902 | Treat a push as a hint to pull while the agent runs. Poll with `NSBackgroundActivityScheduler` (RS-620) and keep the Mac awake with `ProcessInfo` activities while a Hub role runs (see 3.7). |
| Linux | partially supported | A systemd timer with `WakeSystem=true` resumes the system from suspend if the hardware supports it, and does not suspend it again. [Documented: RS-631] A Wake-on-LAN magic packet needs a supporting motherboard and network adapter, a wired connection unless Wake on Wireless is available, BIOS or UEFI settings and driver setting `wol g`. [Documented: RS-634] No vendor push service applies to Linux in the sources read. [Inferred: from RS-631 and RS-634, which describe local timers and Wake-on-LAN only.] | RS-631, RS-634 | Devices poll the Hub. The Hub is woken by Wake-on-LAN or by a timer. |
| NAS | partially supported | Wake-on-LAN may work only from a sleep state on some motherboards, and an ErP setting can disable the adapter's power. [Documented: RS-634] Unraid documents Wake-on-LAN from a shutdown or sleep state. It needs NIC support, an enabled BIOS or UEFI setting, power connection and an Ethernet cable, and it is not supported over Wi-Fi. [Documented: RS-904] Unraid warns that not every system sleeps or wakes reliably and says to test before relying on it. [Documented: RS-904] OpenMediaVault can schedule shutdown, hibernation or suspend times with cron. [Documented: RS-903] Scheduled power-on settings of other NAS products are not confirmed. [Unverified: UC-607] | RS-634, RS-903, RS-904 | Keep the Hub NAS always on or wake it with Wake-on-LAN. |

### 3.7 Power constraints

| Platform | Status | Finding | Research_Source | Fallback or limitation |
|---|---|---|---|---|
| Android | partially supported | Doze ignores wake locks and suspends network access and jobs. [Documented: RS-606] Expedited work runs against a quota derived from the standby bucket and process importance, and the quota does not limit work while the app is in the foreground. [Documented: RS-605] The `BatteryNotLow`, `RequiresCharging` and `DeviceIdle` constraints are available. [Documented: RS-605] | RS-605, RS-606 | Run bulk work while charging on an unmetered network and checkpoint often. |
| iOS | partially supported | A processing task request can require external power and network connectivity. [Documented: RS-611] The system runs processing tasks when the device is idle and may choose a time such as overnight while the device charges. [Documented: RS-610, RS-608] | RS-608, RS-610, RS-611 | Same as Android. |
| Windows | supported | `SetThreadExecutionState` with `ES_SYSTEM_REQUIRED` and `ES_CONTINUOUS` keeps the system in the working state while the app processes events. [Documented: RS-628] The function cannot prevent the user from putting the computer to sleep, for example by closing the lid or pressing the power button. [Documented: RS-628] Away mode is for media applications and should not be enabled on portable computers. [Documented: RS-628] Battery saver limits background activity. [Documented: RS-630] | RS-628, RS-630 | Request the execution state only while work runs, and release it afterwards. |
| macOS | supported | `ProcessInfo.beginActivity(options:reason:)` marks an activity, and the `idleSystemSleepDisabled` option prevents idle sleep. [Documented: RS-624, RS-625] The scheduler lets an activity defer when the Mac runs on battery. [Documented: RS-620] | RS-620, RS-624, RS-625 | Not applicable. |
| Linux | supported | Flatpak portals include inhibiting the session from suspending or idling. [Documented: RS-633] A systemd timer's `AccuracySec=` coalesces wake-ups to save power. [Documented: RS-631] Inhibition for an unsandboxed process was not read. [Unverified: UC-604] | RS-631, RS-633 | Not applicable. |
| NAS | partially supported | OpenMediaVault sets the CPU frequency governor (conservative by default on x86, ondemand otherwise), sets the action of the power button, and defines scheduled shutdown, hibernation or suspend times. [Documented: RS-903] Unraid manages sleep through the Dynamix S3 Sleep plugin or manual commands. Manual Wake-on-LAN settings do not persist across reboots unless added to the boot configuration. [Documented: RS-904] Disk spin-down policy is not described in the pages read, and the Synology page (RS-637) was unavailable. [Unverified: UC-901] The status is a judgment from the two products read. [Inferred: from RS-903 and RS-904, which show power controls exist and give no common NAS-wide policy.] | RS-903, RS-904 | Design the Hub for an always-on NAS. Treat a scheduled sleep as an option the operator tests. |

## 4. Documented limits (5.3)

Each limit is a quantity or a named restriction with its Research_Source.

| Platform | API | Limit | Research_Source |
|---|---|---|---|
| Android | WorkManager | Minimum periodic interval is 15 minutes. | RS-605 |
| Android | WorkManager | Minimum backoff delay is 10 seconds. The default policy is exponential with 30 seconds. | RS-605 |
| Android | WorkManager | Expedited work is limited by a quota that depends on the standby bucket and process importance. It is meant for tasks that finish within a few minutes. | RS-605 |
| Android | Foreground service | `dataSync` and `mediaProcessing` services may run a total of 6 hours in 24 hours while the app is in the background, on apps that target Android 15 or higher. | RS-607 |
| Android | Doze | `setAndAllowWhileIdle()` and `setExactAndAllowWhileIdle()` fire at most once per nine minutes per app. | RS-606 |
| Android | App Standby | Idle apps get network access about once a day when the device is idle for long periods. | RS-606 |
| Android | Doze | WorkManager tasks, jobs and syncs do not run until a maintenance window. | RS-606 |
| Android | MediaStore | `READ_MEDIA_IMAGES` and `READ_MEDIA_VIDEO` are restricted to specific use cases under Google Play policy. | RS-600 |
| Android | MediaStore | `MediaStore.Files` shows only the app's own media under scoped storage. | RS-600 |
| Android | Photo picker | Available on Android 11 or higher with updatable system components, and by backport on Android 4.4 to 10. The maximum selection is read from `getPickImagesMaxLimit()`, and its value is not stated. [Unverified: UC-614] | RS-601 |
| Android | SAF | On Android 11 or higher, the tree picker cannot select the internal storage root, a reliable SD card root or `Download`. Neither picker selects files in `Android/data/` or `Android/obb/`. | RS-603 |
| iOS | BackgroundTasks | A refresh task and a background push each give up to 30 seconds. | RS-608 |
| iOS | BackgroundTasks | At most 1 refresh task and 10 processing tasks are scheduled at a time. | RS-609 |
| iOS | BackgroundTasks | Processing tasks run only when the device is idle and are terminated when the user starts using it. | RS-610 |
| iOS | Background push | More than 3 background pushes per hour are rate limited. | RS-608 |
| iOS | Background `URLSession` | HTTP and HTTPS only. Uploads from a file only. A force-quit cancels transfers and prevents relaunch. | RS-617, RS-618 |
| iOS | PhotoKit | Network access to download from iCloud is off by default. Limited library access is a named authorization status. | RS-616, RS-614 |
| Windows | WNS | Channel URIs expire after 30 days. Routine generic updates are limited to at most one per 30 minutes. Tile and badge notifications expire three days after download by default. | RS-630 |
| Windows | `broadFileSystemAccess` | Restricted capability. A toggle in Settings terminates the running app. | RS-627 |
| macOS | `NSBackgroundActivityScheduler` | Suited to intervals of 10 minutes or more. | RS-620 |
| macOS | App Sandbox | Access limited to the container, with entitlements for `~/Downloads` and `~/Pictures`. | RS-621 |
| Linux | inotify | Three named limits: `max_queued_events`, `max_user_instances` and `max_user_watches`. Overflow drops events. Default values are not stated. [Unverified: UC-605] | RS-632 |
| Linux | systemd timer | `AccuracySec=` defaults to 1 minute. `WakeSystem=` needs hardware support and privileges. | RS-631 |
| NAS | Wake-on-LAN | Needs hardware support, wired connection, BIOS or UEFI enablement and driver setting. | RS-634 |

## 5. Fallbacks and platform-specific limitations

### 5.1 Capability-level feasibility

Each row is a capability the Ecosystem plans. A row is listed when the capability is partially supported or unsupported on at least one platform (5.5). The status in a platform cell is a judgment. [Inferred: from the section 3 cells named in the row.]

| Planned capability | Platform | Status | Reason (section 3 cell) | Fallback or limitation |
|---|---|---|---|---|
| Continuous background upload without opening the app | Android | partially supported | Work is interruptible and delayed in Doze (3.2, 3.7). | Resumable chunked upload under WorkManager constraints. Foreground service for user-initiated bulk transfer. |
| Continuous background upload without opening the app | iOS | partially supported | Short windows, idle-only processing, force-quit cancels (3.2). | Background `URLSession` for resumable HTTPS upload. Bulk ingestion happens while the user has the app open. |
| Always-on peer or listener process on a mobile Device | Android | unsupported | Doze suspends network and jobs. A persistent connection should use FCM instead of an own connection (3.2, 3.6). [Documented: RS-606] | The Device initiates connections. The Hub sends a push as a hint. |
| Always-on peer or listener process on a mobile Device | iOS | unsupported | The system places apps in the background at any time and grants limited background time. [Documented: RS-608] The Syncthing project states that iOS restrictions make it hard to run Syncthing reliably and does not plan an official iOS client. [Documented: RS-635] | Same as Android. The Device is never a required peer for another node. |
| Run the Hub or a Storage_Target on a mobile Device | Android, iOS | unsupported | Follows from the two rows above. [Inferred: from RS-606, RS-608 and RS-635.] | Hub and Storage_Target roles are assigned to desktop, server or NAS nodes by Policy. |
| BackgroundTasks API for deferrable work | macOS | unsupported | The processing task classes are not listed for macOS. [Documented: RS-610] | `NSBackgroundActivityScheduler` or a launch agent. |
| Full-library discovery with change tracking | Android | partially supported | Restricted media permissions and no persistent-change API in the sources read (3.1). | Photo picker or SAF tree. MediaStore version check for change detection. |
| Full-library discovery with change tracking | iOS | partially supported | Limited authorization possible and iCloud originals need download (3.1). | Report limited access as a Device state. Enable network access for originals. |
| Path-based file access | Android | partially supported | Content URIs only, with provider-dependent flags (3.3). | Read through `ContentResolver` and copy into app-specific storage when needed. |
| Path-based file access | iOS | partially supported | PhotoKit resources, not paths (3.3). | Export resources to app-private storage. |
| File-system change events | Linux | partially supported | inotify overflow and coalescing (3.3). | Periodic scan as the repair path. |
| Custom transport in the background | iOS | unsupported | HTTP and HTTPS only in background sessions (3.4). [Documented: RS-618] | HTTPS chunked upload. |
| Remote wake of a sleeping node | Windows, macOS, Linux, NAS | partially supported | Timer wake and Wake-on-LAN depend on hardware (3.6). A scheduled wake of a Mac is unverified (UC-900). | Always-on Hub, scheduled wake, or Wake-on-LAN when supported. |
| Push to wake a Device | Android, iOS, Windows, macOS | partially supported | Push is best effort and throttled. On macOS it reaches only a running app (3.6). | Treat push as a hint and pull on schedule. |
| Device-side permission to read all media | Android, iOS, Windows | partially supported | The user can limit or revoke access (3.5). | Report the state, do not retry in a loop, and never claim a complete Library under limited access. |

### 5.2 Platform-specific limitations to carry forward

| Limitation | Where it matters | Carry-forward |
|---|---|---|
| iOS limited-library authorization and iCloud-only originals. | Controlled ingestion and Library completeness. | Device state records authorization level and assets that could not be read (Device synchronization document, task 7.2). |
| Android restricted media permissions. | Discovery on Android. | The discovery document (task 7.1) states which grant each discovery path needs. |
| Mobile Devices cannot be always-on peers. | Roles, Storage_Target eligibility. | Operating_Modes and role documents (R2). |
| Background transfer in iOS is HTTP and HTTPS only. | Transport choice. | Technology Evaluation_Tables for networking (task 3.8). |

## 6. Unverified claims and source gaps

Claims labelled Unverified in this document are indexed in the [unverified-claims index](../10-validation/unverified-claims-index.md) as UC-600 to UC-615, UC-900 and UC-901.

| Identifier | Subject | Section |
|---|---|---|
| UC-600 | Syncthing on Android and the Android limits. | [7](#7-resolution-of-uc-218) |
| UC-601 | Unpackaged Windows desktop app access and always-on Windows service limits. | [3.1](#31-media-access), [3.2](#32-background-execution) |
| UC-602 | macOS push channel and scheduled wake. The push part is now covered by RS-900 to RS-902 (3.6). The scheduled-wake part continues as UC-900. | [3.6](#36-push-and-wake-mechanisms) |
| UC-603 | iOS numeric processing-task runtime and launch frequency. | [3.2](#32-background-execution) |
| UC-604 | Linux inhibition of suspend for an unsandboxed process. | [3.7](#37-power-constraints) |
| UC-605 | Default values of the inotify limits. | [3.3](#33-file-system-access) |
| UC-606 | FCM delivery behavior and delivery without Google services. | [3.6](#36-push-and-wake-mechanisms) |
| UC-607 | NAS wake, scheduled power-on and power policy. Covered for OpenMediaVault and Unraid by RS-903 and RS-904. Other NAS products and spin-down continue as UC-607 and UC-901. | [3.6](#36-push-and-wake-mechanisms), [3.7](#37-power-constraints) |
| UC-608 | Container or plugin hosting for a Hub on NAS products other than Unraid. | [3.2](#32-background-execution) |
| UC-609 | iOS access to files outside the photo library. | [3.3](#33-file-system-access) |
| UC-610 | Android `MANAGE_EXTERNAL_STORAGE` and Play policy for full-library backup. | [3.1](#31-media-access), [3.5](#35-storage-permission-model) |
| UC-611 | Local-network permission rules on iOS and Android. | [3.4](#34-networking) |
| UC-612 | Firewall prompts for inbound listeners on Windows. | [3.4](#34-networking) |
| UC-613 | Wake-on-LAN support from Windows and macOS. | [3.6](#36-push-and-wake-mechanisms) |
| UC-614 | Value of the photo picker maximum selection. | [4](#4-documented-limits-53) |
| UC-615 | Sharing protocols available on NAS products. | [3.4](#34-networking) |
| UC-900 | macOS scheduled wake (for example Power Nap). | [3.6](#36-push-and-wake-mechanisms) |
| UC-901 | NAS disk spin-down and hibernation policy. | [3.7](#37-power-constraints) |

Unavailable sources: RS-636 (FCM client documentation) and RS-637 (Synology power-management help) returned no usable content on 2026-11-30 (see the register). Claims that depend only on them are Unverified. They are retried at the next research pass.

## 7. Resolution of UC-218

UC-218 stated that Syncthing meets the background-execution, power and permission limits of Android and iOS. The two platforms give different answers.

- iOS: The Syncthing project states that iOS has significant restrictions on background processing that make it very hard to run Syncthing reliably, and it has no plans to officially support iOS. A third-party app that incorporates Syncthing works within the limits. [Documented: RS-635] The matrix confirms the limits themselves (3.2, 3.6). The claim as written is therefore not true for iOS. [Inferred: from RS-635 and the iOS cells in 3.2.]
- Android: The pages read describe no Syncthing Android behavior under Doze, standby buckets or the 6-hour foreground-service limit. [Unverified: UC-600]

UC-218 is marked resolved as refuted for iOS. Its Android part continues as UC-600. The Syncthing document's Limitations row now points to this section.

## 8. Use of this matrix in later documents

- The role and Operating_Mode documents assign Hub and Storage_Target roles only to nodes that can run always-on (5.1, third row).
- The discovery and synchronization documents (tasks 7.1 and 7.2) treat every mobile background run as interruptible and record the grant each discovery path needs.
- The technology Evaluation_Tables (task 3.8) use the iOS background-transport limit and the Android permission limits as criteria evidence.
- Any ADR that depends on a cell with status unverified cites the UC identifier in its confidence statement.
