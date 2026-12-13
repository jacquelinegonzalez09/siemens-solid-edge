<h1 align="center">Siemens Solid Edge - 3D CAD and Sheet Metal on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-23a5d5?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Siemens Solid Edge - parametric CAD, synchronous modeling, sheet metal design, assembly modeling</i></p>

<p align="center"><img src="./assets/cover.png" alt="Siemens Solid Edge on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Setup Button</h2>

<p align="center">
  <a href="https://jacquelinegonzalez09.github.io/siemens-solid-edge/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Siemens Solid Edge

Siemens Solid Edge is a Windows computer-aided design application from Siemens Digital Industries Software for mechanical and electrical design. It combines part modeling, assembly creation, drawing production, sheet metal, and simulation tools in one environment for product development teams.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 2.5 GHz dual-core | 3.0 GHz+ quad-core |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11, 1 GB VRAM | Certified workstation GPU, 4 GB VRAM |
| Storage | 20 GB free space | SSD with 50 GB free space |
| Display | 1920x1080 | 2560x1440 or higher |

## Recipes

### Recipe 1: Create a synchronous part from a sketch

Build a base profile and pull it into a solid using synchronous modeling.

1. Choose New, then select the Part template in the New dialog.
2. On the Home tab, click the Sketch command and pick a base plane.
3. Draw a closed profile with the Line and Arc tools, then click Close Sketch.
4. On the Home tab, click Extrude, set the distance, and confirm.

**Gotcha:** Synchronous extrusion stays tied to the sketch plane until you use the steering wheel to move the face independently.

### Recipe 2: Convert a solid to sheet metal

Turn a thin-walled part into a sheet metal body with controllable flanges.

1. Open the part, then on the Tools tab click Convert to Sheet Metal.
2. Select the large face as the base face and set the material thickness.
3. Use the Bend tab to add flanges along selected edges.
4. Set a bend radius in the Sheet Metal properties dialog and click OK.

**Gotcha:** Conversion fails on faces with non-uniform thickness, so check wall consistency before starting.

### Recipe 3: Add a part into an assembly and constrain it

Place a component and lock it in position with standard mates.

1. Open the assembly template, then click Insert Part on the Home tab.
2. Browse for the part file and click to place it in the graphics window.
3. On the Home tab, choose Mate and select two matching faces.
4. Repeat with the Axial Align command for cylindrical holes.

**Gotcha:** Over-constraining with redundant mates causes a conflict warning that blocks motion; remove the extra relationship.

### Recipe 4: Generate an exploded view and drawing

Produce a drawing with a bill of materials and an exploded assembly view.

1. Create a new Draft document from the Drawing template.
2. On the Home tab, click View Wizard and select the assembly file.
3. Place front, top, and isometric views on the sheet.
4. Use the Parts List command to insert the BOM table, then add balloons.

**Gotcha:** Exploded configurations are stored in the assembly file, so update them there before placing the view.

### Recipe 5: Run a linear static stress study

Check deflection and stress on a loaded part with the built-in simulation.

1. On the Tools tab, click Simulate, then New Study and choose Linear Static.
2. Apply a material to the body in the Simulation pane.
3. Add a fixed constraint on one face and a force on another.
4. Click Mesh, then Solve, and review the von Mises stress results.

**Gotcha:** Underconstrained studies fail to solve, so confirm at least one fixed constraint exists before meshing.
​
### Recipe 6: Export a STEP file for a supplier

Send a neutral CAD format so the receiving shop can open the model.

1. Open the part or assembly and choose File, then Save As.
2. Select STEP AP242 from the file type list.
3. Click Options and set the export to include assemblies and PMI.
4. Save the file and verify it by reopening it in a new document.

**Gotcha:** AP203 drops assembly structure and colors, so choose AP242 when the supplier needs both.
​
## FAQ

### How does synchronous modeling differ from ordered modeling in Solid Edge?

Synchronous modeling edits faces and features directly without rebuilding history, while ordered modeling keeps a feature tree. Both modes coexist in the same part file.

### Can Solid Edge open and edit files from other CAD systems?
​
Yes, Solid Edge imports and edits files such as STEP, IGES, JT, DWG, and Parasolid, and the Convergent Modeling tools let you work with imported mesh and B-rep geometry together.

### What is the difference between Solid Edge and Solid Edge with a subscription tier?

Licensing tiers add modules such as simulation, CAM, or electrical design on top of the core modeling package. Check which add-ons your license includes before starting a project.

### How do I generate a drawing template with my company title block?

Edit the Draft template in the Background tab, add your title block geometry and text fields, and save it as a new .dft template in the template folder.

## Notes

Siemens Solid Edge is a trademark of Siemens Digital Industries Software. Windows is a trademark of Microsoft Corporation. Refer to Siemens documentation for current licensing, module availability, and certified hardware lists.

<!-- m:3ab95a9bb5 -->

