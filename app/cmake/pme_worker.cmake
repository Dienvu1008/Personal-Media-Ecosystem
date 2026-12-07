# Builds the parser worker (core/pme_import, binary pme_worker) and installs it next to the app
# executable, where the binding looks for it (session::default_worker). Included by the Windows
# and Linux CMake files. Without it the app still runs, but parses no metadata.
set(PME_CORE_DIR "${CMAKE_CURRENT_LIST_DIR}/../../core")
set(PME_WORKER_TARGET_DIR "${CMAKE_BINARY_DIR}/pme_worker")
if(WIN32)
  set(PME_WORKER_NAME "pme_worker.exe")
else()
  set(PME_WORKER_NAME "pme_worker")
endif()

add_custom_target(pme_worker ALL
  COMMAND cargo build --release --locked -p pme_import --bin pme_worker
          --manifest-path "${PME_CORE_DIR}/Cargo.toml"
          --target-dir "${PME_WORKER_TARGET_DIR}"
  COMMENT "Building the parser worker"
  VERBATIM)

install(PROGRAMS "${PME_WORKER_TARGET_DIR}/release/${PME_WORKER_NAME}"
  DESTINATION "${CMAKE_INSTALL_PREFIX}"
  COMPONENT Runtime)
