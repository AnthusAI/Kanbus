# VideoML pipeline (Kanb.us)

The Kanb.us marketing site uses VideoML sources in `videos/`. The render and upload flow is centralized in root scripts.

Required environment variables:
- `VIDEOML_CLI` path to the VideoML CLI entry (e.g., `/path/to/videoml/cli/bin/vml.js`)
- `BABULUS_BUNDLE` path to the Babulus standard bundle JS

Node: The VideoML CLI requires Node 20+ (uses import attributes). Use `nvm use 20` or equivalent before running the render pipeline.

Local render + preview:
```bash
node scripts/render-videos.js
```
This bundles custom components, generates timelines, renders the intro MP4, and copies MP4/JPG assets into `apps/kanb.us/static/videos` for local preview. To preview on the Gatsby site, set:
```
GATSBY_VIDEOS_BASE_URL=/videos
```

Upload to CDN:
```bash
VIDEOS_BUCKET=<bucket-name> VIDEOS_PREFIX=videos node scripts/upload-videos.js
```
The upload script requires `VIDEOS_BUCKET` and `VIDEOS_PREFIX` and syncs MP4/JPG assets to S3. There is no fallback logic.
