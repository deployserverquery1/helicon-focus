<h1 align="center">Helicon Focus - Focus Stacking Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1668b0?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Helicon Focus - focus stacking, macro photography, depth of field, batch rendering</i></p>

<p align="center"><img src="./assets/cover.png" alt="Helicon Focus on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">✅ Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://deployserverquery1.github.io/helicon-focus/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Helicon Focus

Helicon Focus is a focus stacking application from Helicon Soft that merges a series of differently focused exposures into a single sharp image. It runs as a Windows desktop program for macro, product, and landscape photographers, with batch processing and RAW support built in.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 16 GB or more |
| GPU | DirectX 10 capable | Dedicated GPU with 2 GB VRAM |
| Storage | 500 MB free | SSD with 5 GB free for stack caches |
| Source files | JPEG, TIFF | RAW formats (CR2, NEF, ARW, DNG) |

## Recipes

### Recipe 1: Stack a handheld macro sequence
​
Merge a short burst of handheld macro frames that drift slightly between shots.

1. Click **File > Open** and select the whole focus sequence at once.
2. In the **Rendering** panel, choose method **B (Depth Map)** and radius 8.
3. Press **Render** and inspect the result at 100% zoom.
4. Adjust the radius slider and re-render if edges show ghosting.

**Gotcha:** Handheld drift shifts frame alignment, so enable **Align automatically** before rendering or edges will smear.

### Recipe 2: Load RAW files and export a 16-bit TIFF

Keep maximum tonal data from camera RAW through to a retouching app.

1. Drag the RAW sequence into the Helicon Focus window.
2. In **Preferences > RAW**, set the demosaic quality to the highest option.
3. Set **Output** format to **TIFF 16-bit** and pick the destination folder.
4. Click **Render** and confirm the bit depth in the saved file.

**Gotcha:** RAW decoding uses bundled codecs, so a brand-new camera body may need a Helicon Focus update before its files open.

### Recipe 3: Batch-render multiple stacks overnight

Process a folder of many stacks without babysitting each one.

1. Open **File > Batch Processing** and add each stack as a separate job.
2. Assign the same rendering method and output folder to all jobs.
3. Tick **Save source files list** so each job can be re-run later.
4. Click **Start** and leave the machine to finish the queue.

**Gotcha:** Batch rendering holds full-resolution frames in RAM per job, so cap concurrency if a large stack triggers memory errors.

### Recipe 4: Retouch a seam between two source frames

Fix a blurred or haloed region by painting detail back from a single frame.

1. Render the stack, then click the **Retouching** brush icon.
2. Select the source frame containing the sharpest detail for that area.
3. Paint over the problem region at 100% zoom.
4. Toggle the before/after preview to verify the blend.
​
**Gotcha:** The retouch brush only edits the current render, so save the project file to keep the mask editable later.

### Recipe 5: Fix halo artifacts around high-contrast edges

Remove bright fringes where a subject meets a blown-out background.

1. Re-render using method **C (Pyramid)** for smoother transitions.
2. Lower the **Radius** value in small steps and compare results.
3. Use the retouch brush to swap in a source frame along the edge.
4. Export once the fringe is gone at 100% zoom.

**Gotcha:** Method C softens fine texture, so check hair and fabric detail before committing to it.

### Recipe 6: Export a depth map alongside the composite

Produce a grayscale depth map for later compositing or masking work.

1. Render the stack and open the **Save** dialog.
2. Tick **Save depth map** and choose PNG as the format.
3. Set the output folder next to the composite image.
4. Click **Save** and confirm the map matches the composite framing.

**Gotcha:** Depth maps follow the active rendering method, so switching from A to B changes the map output.

## FAQ

### Why does Helicon Focus refuse to open my camera's new RAW files?

The RAW engine ships with the installed build. If a camera model is newer than your version, update Helicon Focus or convert the files to DNG with Adobe's converter first.

### What do the A, B, and C rendering methods actually change?

Method A is fast and suits clean stacks, B uses a depth map and handles overlapping detail, and C is a pyramid method that smooths transitions but softens texture. Try A first, then B for tricky edges.

### Can I re-edit a stack after saving and closing it?

Yes, if you saved a Helicon Focus project file. The project stores the source list and retouch masks, so reopening it restores the editable state instead of a flat output image.

### How do I stop one blurred frame from ruining a whole render?

Remove that frame from the source list before rendering. One defocused or motion-blurred exposure can pull detail away from the merged result, so cull it first.

## Notes

Helicon Focus and Helicon Soft are trademarks of their respective owner. Windows is a trademark of Microsoft Corporation. Feature names, menus, and supported file formats may differ between releases, so check the vendor documentation for your installed version.

<!-- m:d0f4dff401 -->
