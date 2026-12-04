# Privacy

Speech recognition runs 100% locally through whisper.cpp on your own graphics card or processor. There is no account
and no cloud service. Your audio and your dictated text are never uploaded.

Eqho uses the network only to:

- **Download a voice model you choose**, over HTTPS from Hugging Face, during setup or in the Models tab.
- **Check the Store license** (Microsoft Store version only) for your trial or purchase.
- **Send anonymous usage stats, only if you opt in.** This is off by default and can be changed during setup or in
  Settings → Data & Trash. Official releases send anonymous feature and hardware details to PostHog EU
  (`eu.i.posthog.com`) with no person profiles and no IP address. Audio, transcripts, file names, window titles and
  clipboard data are never sent. Source builds without a build-time key cannot send anything.

Your settings, history, logs and models stay on your computer; [Install and uninstall](install.md) lists where. The
full [privacy policy](https://eqho.damt.xyz/privacy/) is on the website.
