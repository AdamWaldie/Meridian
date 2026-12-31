# Meridian

A local project manager with a Rust core and native Windows, Linux and macOS clients.

The original site layout and media are in site/. Before publishing, replace YOUR-OWNER with your GitHub owner and update the historical release data and screenshots. For build instructions see CONTRIBUTING.md. Run cargo test --locked --no-default-features from core for the shared logic. Build all clients and bindings together because the native entry points now use meridian_.

## Moving existing work

Meridian uses separate application data folders. Export from the previous app first, then import into Meridian. Choose a bundle for attachments. Keep the original until you verify your projects and files. Reconfigure local settings, connector credentials and repository paths separately. Update any automation to use the meridian executable and MERIDIAN_ environment variables.
