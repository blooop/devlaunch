window.BENCHMARK_DATA = {
  "lastUpdate": 1798818316656,
  "repoUrl": "https://github.com/blooop/devlaunch",
  "entries": {
    "devlaunch launch stages": [
      {
        "commit": {
          "author": {
            "name": "Austin Gregg-Smith",
            "username": "blooop",
            "email": "blooop@gmail.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "451b2824babfcb190cf3aebcc8d137b2d4bcdf3a",
          "message": "Merge pull request #205 from blooop/wayfinder/devlaunch-bench-reset-script\n\nbench: put the cold reset in a script pixi's task shell cannot re-parse",
          "timestamp": "2026-08-14T21:25:46Z",
          "url": "https://github.com/blooop/devlaunch/commit/451b2824babfcb190cf3aebcc8d137b2d4bcdf3a"
        },
        "date": 1786743174776,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.260593,
            "range": "± 0.062043",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.316873,
            "range": "± 0.006671",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000608,
            "range": "± 9.1e-05",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.577569,
            "range": "± 0.058759",
            "unit": "s",
            "extra": "runs=5/5 wall=1.687662s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.17127,
            "range": "± 0.060149",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.841949,
            "range": "± 0.503519",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.376468,
            "range": "± 0.051533",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.177795,
            "range": "± 0.118466",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.56797,
            "range": "± 0.619607",
            "unit": "s",
            "extra": "runs=5/5 wall=10.673897s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Austin Gregg-Smith",
            "username": "blooop",
            "email": "blooop@gmail.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "451b2824babfcb190cf3aebcc8d137b2d4bcdf3a",
          "message": "Merge pull request #205 from blooop/wayfinder/devlaunch-bench-reset-script\n\nbench: put the cold reset in a script pixi's task shell cannot re-parse",
          "timestamp": "2026-08-14T21:25:46Z",
          "url": "https://github.com/blooop/devlaunch/commit/451b2824babfcb190cf3aebcc8d137b2d4bcdf3a"
        },
        "date": 1786743316600,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.970484,
            "range": "± 0.057505",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.221477,
            "range": "± 0.004757",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000723,
            "range": "± 0.00013",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.193377,
            "range": "± 0.059905",
            "unit": "s",
            "extra": "runs=5/5 wall=1.312675s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.929991,
            "range": "± 0.117798",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.175593,
            "range": "± 0.042398",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.230405,
            "range": "± 0.008125",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.940905,
            "range": "± 0.148331",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.29324,
            "range": "± 0.197147",
            "unit": "s",
            "extra": "runs=5/5 wall=9.417492s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Austin Gregg-Smith",
            "username": "blooop",
            "email": "blooop@gmail.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "451b2824babfcb190cf3aebcc8d137b2d4bcdf3a",
          "message": "Merge pull request #205 from blooop/wayfinder/devlaunch-bench-reset-script\n\nbench: put the cold reset in a script pixi's task shell cannot re-parse",
          "timestamp": "2026-08-14T21:25:46Z",
          "url": "https://github.com/blooop/devlaunch/commit/451b2824babfcb190cf3aebcc8d137b2d4bcdf3a"
        },
        "date": 1786743478666,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.062208,
            "range": "± 0.072889",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.287913,
            "range": "± 0.027977",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000761,
            "range": "± 5.7e-05",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.352665,
            "range": "± 0.098746",
            "unit": "s",
            "extra": "runs=5/5 wall=1.47404s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.070026,
            "range": "± 0.062937",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.391234,
            "range": "± 0.420437",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.17157,
            "range": "± 0.017001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.191721,
            "range": "± 0.192367",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.801629,
            "range": "± 0.450774",
            "unit": "s",
            "extra": "runs=5/5 wall=9.92642s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f5f1333211350afdd076669c3782e739ca851f5d",
          "message": "Merge pull request #206 from blooop/wayfinder/devlaunch-168\n\nOne cold-path setup pass: the hostname folds into the probe's trip, with per-stage outcomes",
          "timestamp": "2026-08-14T23:45:07+02:00",
          "tree_id": "ec28322c21c512815fdbdda4dd45aed5085ba95c",
          "url": "https://github.com/blooop/devlaunch/commit/f5f1333211350afdd076669c3782e739ca851f5d"
        },
        "date": 1786744018623,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.156413,
            "range": "± 0.066612",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.275193,
            "range": "± 0.010525",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00074,
            "range": "± 0.000105",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.4227,
            "range": "± 0.070893",
            "unit": "s",
            "extra": "runs=5/5 wall=1.546044s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.138134,
            "range": "± 0.088655",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.352756,
            "range": "± 0.443185",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.188916,
            "range": "± 0.0116",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.97582,
            "range": "± 0.074469",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.713978,
            "range": "± 0.390428",
            "unit": "s",
            "extra": "runs=5/5 wall=9.848863s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Austin Gregg-Smith",
            "username": "blooop",
            "email": "blooop@gmail.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "f5f1333211350afdd076669c3782e739ca851f5d",
          "message": "Merge pull request #206 from blooop/wayfinder/devlaunch-168\n\nOne cold-path setup pass: the hostname folds into the probe's trip, with per-stage outcomes",
          "timestamp": "2026-08-14T21:45:07Z",
          "url": "https://github.com/blooop/devlaunch/commit/f5f1333211350afdd076669c3782e739ca851f5d"
        },
        "date": 1786744160701,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.214669,
            "range": "± 0.117559",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.315893,
            "range": "± 0.122456",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000517,
            "range": "± 0.000204",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.525744,
            "range": "± 0.23287",
            "unit": "s",
            "extra": "runs=5/5 wall=1.6298s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.204324,
            "range": "± 0.039394",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.055661,
            "range": "± 0.390366",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.360273,
            "range": "± 0.047576",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.213818,
            "range": "± 0.173148",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 11.049758,
            "range": "± 0.399554",
            "unit": "s",
            "extra": "runs=5/5 wall=11.17111s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fc800ae40ac7dbecd4fb590bc99faa140a065ada",
          "message": "Merge pull request #207 from blooop/wayfinder/devlaunch-160-dl\n\npurge, prune: name the Docker disk neither command frees",
          "timestamp": "2026-08-15T00:20:59+02:00",
          "tree_id": "a23bfa4443313dfc355d180c7dd2c2c3c759da6b",
          "url": "https://github.com/blooop/devlaunch/commit/fc800ae40ac7dbecd4fb590bc99faa140a065ada"
        },
        "date": 1786746178686,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.185999,
            "range": "± 0.187955",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.289685,
            "range": "± 0.024388",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000798,
            "range": "± 0.000103",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.52527,
            "range": "± 0.191872",
            "unit": "s",
            "extra": "runs=5/5 wall=1.656921s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.162031,
            "range": "± 0.075121",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.387818,
            "range": "± 0.076951",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.177991,
            "range": "± 0.007762",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.304796,
            "range": "± 0.83954",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.091737,
            "range": "± 0.846333",
            "unit": "s",
            "extra": "runs=5/5 wall=10.240551s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ba1441047f0caf39cd88925af84386353b070c46",
          "message": "Merge pull request #208 from blooop/wayfinder/devlaunch-162\n\nPin the bare-to-clone object hardlink with a test and state it as the design",
          "timestamp": "2026-08-15T00:40:51+02:00",
          "tree_id": "00ff479a5e071892c322d6091d63d22c4166fc22",
          "url": "https://github.com/blooop/devlaunch/commit/ba1441047f0caf39cd88925af84386353b070c46"
        },
        "date": 1786747366830,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.250994,
            "range": "± 0.109361",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.308688,
            "range": "± 0.15684",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000665,
            "range": "± 0.000099",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.606078,
            "range": "± 0.164912",
            "unit": "s",
            "extra": "runs=5/5 wall=1.730303s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.167056,
            "range": "± 0.069784",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.540599,
            "range": "± 0.042458",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.2736,
            "range": "± 0.009329",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.149141,
            "range": "± 0.104246",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.109049,
            "range": "± 0.142317",
            "unit": "s",
            "extra": "runs=5/5 wall=10.23611s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e3d4639edc53328f592fbdb1d78721b59c4536a5",
          "message": "Merge pull request #209 from blooop/wayfinder/devlaunch-163\n\nThe bare cache becomes the repo's LFS store; workspaces hardlink from it",
          "timestamp": "2026-08-15T01:14:43+02:00",
          "tree_id": "0c281d7eb896ec7fcd9327caa4afd74456a05078",
          "url": "https://github.com/blooop/devlaunch/commit/e3d4639edc53328f592fbdb1d78721b59c4536a5"
        },
        "date": 1786749399284,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.131587,
            "range": "± 0.103081",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.275699,
            "range": "± 1.03272",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000678,
            "range": "± 0.000048",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.475736,
            "range": "± 1.024296",
            "unit": "s",
            "extra": "runs=5/5 wall=1.599436s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.124847,
            "range": "± 0.041789",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.281073,
            "range": "± 0.904872",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.168698,
            "range": "± 0.007212",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.911424,
            "range": "± 0.078596",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.667042,
            "range": "± 0.841094",
            "unit": "s",
            "extra": "runs=5/5 wall=9.785851s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9013d20523275cbb3d114d6160b53a8682302802",
          "message": "Merge pull request #210 from blooop/wayfinder/devlaunch-88\n\nFollow the recorded devpod workspace id, and reconcile the orphans",
          "timestamp": "2026-08-15T02:23:20+02:00",
          "tree_id": "99fabef8263db65019f4979ef60f059cd779f953",
          "url": "https://github.com/blooop/devlaunch/commit/9013d20523275cbb3d114d6160b53a8682302802"
        },
        "date": 1786753515852,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.175963,
            "range": "± 0.11693",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.259193,
            "range": "± 0.037711",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000821,
            "range": "± 0.00009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.47017,
            "range": "± 0.118802",
            "unit": "s",
            "extra": "runs=5/5 wall=1.598543s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.199714,
            "range": "± 0.118773",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.298813,
            "range": "± 0.565284",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.169651,
            "range": "± 0.008125",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.944969,
            "range": "± 0.146224",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.690137,
            "range": "± 0.591844",
            "unit": "s",
            "extra": "runs=5/5 wall=9.829752s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "795e393eee7dbd80eed4692d22f82b382b85a912",
          "message": "Merge pull request #211 from blooop/wayfinder/devlaunch-187\n\nPin git's message locale at the last site that classified translated stderr",
          "timestamp": "2026-08-15T02:46:18+02:00",
          "tree_id": "fa19c0acdf0aeda328e8d3e9bd5b77c5450a2eda",
          "url": "https://github.com/blooop/devlaunch/commit/795e393eee7dbd80eed4692d22f82b382b85a912"
        },
        "date": 1786754904041,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.301431,
            "range": "± 0.079223",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.323403,
            "range": "± 0.006834",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000622,
            "range": "± 0.00011",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.639413,
            "range": "± 0.078764",
            "unit": "s",
            "extra": "runs=5/5 wall=1.759588s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.291841,
            "range": "± 0.121039",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.876656,
            "range": "± 0.521014",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.325483,
            "range": "± 0.036109",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.789295,
            "range": "± 0.280489",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 11.76502,
            "range": "± 0.679322",
            "unit": "s",
            "extra": "runs=5/5 wall=11.885547s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a68aab81bff6c05eaa173de73e0fde6caa9693ae",
          "message": "Merge pull request #213 from blooop/wayfinder/devlaunch-191\n\nResolve the login profile one way, in every writer",
          "timestamp": "2026-08-15T03:10:55+02:00",
          "tree_id": "200099ce42b682c3960fc278b36c5d91dd7cbc2f",
          "url": "https://github.com/blooop/devlaunch/commit/a68aab81bff6c05eaa173de73e0fde6caa9693ae"
        },
        "date": 1786756375555,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.991692,
            "range": "± 0.129659",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.229294,
            "range": "± 0.01926",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000445,
            "range": "± 0.000061",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.241335,
            "range": "± 0.136364",
            "unit": "s",
            "extra": "runs=5/5 wall=1.342155s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.912765,
            "range": "± 0.042207",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.497044,
            "range": "± 0.376705",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.289927,
            "range": "± 0.09825",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.083909,
            "range": "± 0.098648",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.895495,
            "range": "± 0.401152",
            "unit": "s",
            "extra": "runs=5/5 wall=8.999245s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "05dd73da676454c5f35c4a8f444b366591d290e1",
          "message": "Merge pull request #214 from blooop/wayfinder/devlaunch-192\n\nPoint the executable-doc guard at the README as well",
          "timestamp": "2026-08-15T03:39:11+02:00",
          "tree_id": "af0e61afb540b3e41a5a4a3495bbd799f7d8d3ec",
          "url": "https://github.com/blooop/devlaunch/commit/05dd73da676454c5f35c4a8f444b366591d290e1"
        },
        "date": 1786758063921,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.140165,
            "range": "± 0.067689",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.280749,
            "range": "± 0.012071",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000798,
            "range": "± 0.000107",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.422456,
            "range": "± 0.073856",
            "unit": "s",
            "extra": "runs=5/5 wall=1.550219s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.135071,
            "range": "± 0.11122",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.285717,
            "range": "± 0.54899",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.161787,
            "range": "± 0.025266",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.257412,
            "range": "± 0.112515",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.975673,
            "range": "± 0.561607",
            "unit": "s",
            "extra": "runs=5/5 wall=10.108419s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0e392ba6f8caa74a618fbe88b930546848481d52",
          "message": "Merge pull request #215 from blooop/wayfinder/devlaunch-182\n\nSay which of three things a purge removed, not two",
          "timestamp": "2026-08-15T04:05:31+02:00",
          "tree_id": "6d14c784acd898fde42927097e07114097dbfc82",
          "url": "https://github.com/blooop/devlaunch/commit/0e392ba6f8caa74a618fbe88b930546848481d52"
        },
        "date": 1786759656580,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.12933,
            "range": "± 0.122174",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.296709,
            "range": "± 0.137278",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000865,
            "range": "± 0.000115",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.506752,
            "range": "± 0.113077",
            "unit": "s",
            "extra": "runs=5/5 wall=1.641354s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.112784,
            "range": "± 0.089775",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.60138,
            "range": "± 0.082041",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.257245,
            "range": "± 0.004263",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.112354,
            "range": "± 0.178964",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.154731,
            "range": "± 0.293548",
            "unit": "s",
            "extra": "runs=5/5 wall=10.28693s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "630f5d36f460fe144019b5634bf8b87f53afab40",
          "message": "Merge pull request #216 from blooop/wayfinder/devlaunch-184\n\nMake the prune spawn-count fixture earn its removal from real git",
          "timestamp": "2026-08-15T04:59:39+02:00",
          "tree_id": "1281654aa764ad982bc1a84bb19a1f25343a657d",
          "url": "https://github.com/blooop/devlaunch/commit/630f5d36f460fe144019b5634bf8b87f53afab40"
        },
        "date": 1786762887992,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.101093,
            "range": "± 0.0524",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.259803,
            "range": "± 0.020213",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000838,
            "range": "± 0.000114",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.379187,
            "range": "± 0.041671",
            "unit": "s",
            "extra": "runs=5/5 wall=1.501027s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.155344,
            "range": "± 0.171651",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.311879,
            "range": "± 0.084955",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.168077,
            "range": "± 0.008145",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.141407,
            "range": "± 0.187256",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.800674,
            "range": "± 0.294523",
            "unit": "s",
            "extra": "runs=5/5 wall=9.923866s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4e96e53649216d086362ebd267fa44bd4e4ab742",
          "message": "Merge pull request #218 from blooop/wayfinder/devlaunch-188\n\nRetire the auto_fetch knob, and let stale configs keep it harmlessly",
          "timestamp": "2026-08-15T05:16:58+02:00",
          "tree_id": "20de6be5768e93c3755583ed7238a25e2f9edf91",
          "url": "https://github.com/blooop/devlaunch/commit/4e96e53649216d086362ebd267fa44bd4e4ab742"
        },
        "date": 1786763948568,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.026162,
            "range": "± 0.093926",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.221523,
            "range": "± 0.003879",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00061,
            "range": "± 0.000121",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.243095,
            "range": "± 0.093244",
            "unit": "s",
            "extra": "runs=5/5 wall=1.36589s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.918389,
            "range": "± 0.071626",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.483641,
            "range": "± 0.061979",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.232238,
            "range": "± 0.006858",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.369436,
            "range": "± 0.047872",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.912051,
            "range": "± 0.09797",
            "unit": "s",
            "extra": "runs=5/5 wall=9.03679s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9681c6be2db6382dbb38578e6603c891a0e34f42",
          "message": "Merge pull request #219 from blooop/wayfinder/devlaunch-108\n\nMake the claude-code feature's read-only mounts real",
          "timestamp": "2026-08-15T06:06:27+02:00",
          "tree_id": "5da48fa0d35408400cd55c53a7945cdca5c23e2e",
          "url": "https://github.com/blooop/devlaunch/commit/9681c6be2db6382dbb38578e6603c891a0e34f42"
        },
        "date": 1786766933786,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.14178,
            "range": "± 0.060599",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.294224,
            "range": "± 0.036372",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000511,
            "range": "± 0.00002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.474463,
            "range": "± 0.051975",
            "unit": "s",
            "extra": "runs=5/5 wall=1.594641s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.209075,
            "range": "± 0.095574",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.935836,
            "range": "± 0.093308",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.369602,
            "range": "± 0.012068",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.560007,
            "range": "± 0.206573",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 11.212571,
            "range": "± 0.301437",
            "unit": "s",
            "extra": "runs=5/5 wall=11.335037s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "82a60fee8a20ee17201a74c804e572e79041a2a8",
          "message": "Merge pull request #220 from blooop/wayfinder/devlaunch-183\n\nOpt-in dotfiles refresh on attach",
          "timestamp": "2026-08-15T06:36:25+02:00",
          "tree_id": "4e916338b7ee2cb70193e380ae967c63c45db997",
          "url": "https://github.com/blooop/devlaunch/commit/82a60fee8a20ee17201a74c804e572e79041a2a8"
        },
        "date": 1786768713116,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.232068,
            "range": "± 0.057876",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.327069,
            "range": "± 0.006119",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000736,
            "range": "± 0.000101",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.567477,
            "range": "± 0.062212",
            "unit": "s",
            "extra": "runs=5/5 wall=1.690314s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.298282,
            "range": "± 0.098959",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.639875,
            "range": "± 0.45076",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.347558,
            "range": "± 0.025599",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.724053,
            "range": "± 0.200525",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 11.294664,
            "range": "± 0.451609",
            "unit": "s",
            "extra": "runs=5/5 wall=11.420426s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "67e2acf821d1ed51612fdb31e403b9a2aa63f372",
          "message": "Merge pull request #222 from blooop/wayfinder/devlaunch-221\n\nRider sweep: the small debts this week's reviews parked",
          "timestamp": "2026-08-15T07:35:32+02:00",
          "tree_id": "756fb67bf5675bfe939a13a9044687c9c72a67e7",
          "url": "https://github.com/blooop/devlaunch/commit/67e2acf821d1ed51612fdb31e403b9a2aa63f372"
        },
        "date": 1786772258778,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.219963,
            "range": "± 0.136679",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.288599,
            "range": "± 0.032964",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00075,
            "range": "± 0.000089",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.509327,
            "range": "± 0.147334",
            "unit": "s",
            "extra": "runs=5/5 wall=1.644777s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.276455,
            "range": "± 0.164805",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.774564,
            "range": "± 0.079203",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.335263,
            "range": "± 0.021097",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.589707,
            "range": "± 0.192653",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.860513,
            "range": "± 0.398242",
            "unit": "s",
            "extra": "runs=5/5 wall=10.995629s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fd4c50f335f49d7d5323ce89a82014bd647100e2",
          "message": "Merge pull request #223 from blooop/wayfinder/devlaunch-212\n\nLayer GIT_SSH_COMMAND on the inherited env when pushing a branch",
          "timestamp": "2026-08-15T10:24:31+02:00",
          "tree_id": "c367ad7ffd46b8d2949baceb2158e2954e11c416",
          "url": "https://github.com/blooop/devlaunch/commit/fd4c50f335f49d7d5323ce89a82014bd647100e2"
        },
        "date": 1786782399987,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.315862,
            "range": "± 0.044363",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.330897,
            "range": "± 0.006231",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000698,
            "range": "± 0.000103",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.645209,
            "range": "± 0.044263",
            "unit": "s",
            "extra": "runs=5/5 wall=1.774479s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.330497,
            "range": "± 0.070159",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.444201,
            "range": "± 0.050614",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.328803,
            "range": "± 0.011775",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.805611,
            "range": "± 0.134737",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.897479,
            "range": "± 0.148179",
            "unit": "s",
            "extra": "runs=5/5 wall=11.023219s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1c93b3bd7a4b0e3ee421be7837acba2fe53074d8",
          "message": "Merge pull request #226 from blooop/wayfinder/devlaunch-217\n\nResolve the provider runner at call time, not at import",
          "timestamp": "2026-08-15T10:47:25+02:00",
          "tree_id": "2b37673d8cb8eaf0a34c1b80806663ed3522c1f6",
          "url": "https://github.com/blooop/devlaunch/commit/1c93b3bd7a4b0e3ee421be7837acba2fe53074d8"
        },
        "date": 1786783761150,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.104158,
            "range": "± 0.070982",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.260292,
            "range": "± 0.00906",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000681,
            "range": "± 0.000155",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.379496,
            "range": "± 0.06553",
            "unit": "s",
            "extra": "runs=5/5 wall=1.514035s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.089908,
            "range": "± 0.1788",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.668674,
            "range": "± 0.083125",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.261919,
            "range": "± 0.00688",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.018249,
            "range": "± 0.098715",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.21883,
            "range": "± 0.230875",
            "unit": "s",
            "extra": "runs=5/5 wall=10.366015s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "044498b72100c95cb9c060fcecb056599eddb0f7",
          "message": "Merge pull request #228 from blooop/wayfinder/devlaunch-180\n\nLeave the schema header behind when a rename was refused",
          "timestamp": "2026-08-15T12:49:01+02:00",
          "tree_id": "607d372ec339e097673d4df7614db68f7598cbc4",
          "url": "https://github.com/blooop/devlaunch/commit/044498b72100c95cb9c060fcecb056599eddb0f7"
        },
        "date": 1786791076658,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.19689,
            "range": "± 0.194665",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.460454,
            "range": "± 0.107461",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000506,
            "range": "± 0.000065",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.577441,
            "range": "± 0.242642",
            "unit": "s",
            "extra": "runs=5/5 wall=1.676542s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.225124,
            "range": "± 0.145535",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.659813,
            "range": "± 0.075093",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.31316,
            "range": "± 0.018287",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.926613,
            "range": "± 0.27713",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.129958,
            "range": "± 0.421944",
            "unit": "s",
            "extra": "runs=5/5 wall=10.228652s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1bb34c4a9446a7837f6097273bf071867d7f00ae",
          "message": "Merge pull request #229 from blooop/wayfinder/devlaunch-227\n\nOffer reconcile before delete in the orphaned-containers notice",
          "timestamp": "2026-08-15T13:06:50+02:00",
          "tree_id": "b8e1ad474716987d4e40025de578ca8742aeaa9f",
          "url": "https://github.com/blooop/devlaunch/commit/1bb34c4a9446a7837f6097273bf071867d7f00ae"
        },
        "date": 1786792119650,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.09797,
            "range": "± 0.081254",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.258225,
            "range": "± 0.03915",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00084,
            "range": "± 0.000125",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.415219,
            "range": "± 0.084622",
            "unit": "s",
            "extra": "runs=5/5 wall=1.539795s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.066559,
            "range": "± 0.055241",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.396666,
            "range": "± 0.511471",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.16364,
            "range": "± 0.006514",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.06212,
            "range": "± 0.176504",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.700998,
            "range": "± 0.620696",
            "unit": "s",
            "extra": "runs=5/5 wall=9.82267s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1c686af276667e2059787ee0b4ad8610d641909b",
          "message": "Merge pull request #231 from blooop/wayfinder/devlaunch-224\n\nRead a URL-shaped workspace source as a remote, not as a path",
          "timestamp": "2026-08-15T13:37:46+02:00",
          "tree_id": "26f13a03e0ddb353e1dc62f51311624d65995e1c",
          "url": "https://github.com/blooop/devlaunch/commit/1c686af276667e2059787ee0b4ad8610d641909b"
        },
        "date": 1786793978445,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.099545,
            "range": "± 0.084075",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.281405,
            "range": "± 0.013112",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000612,
            "range": "± 0.000107",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.361441,
            "range": "± 0.081107",
            "unit": "s",
            "extra": "runs=5/5 wall=1.511254s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.111205,
            "range": "± 0.077019",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.266347,
            "range": "± 0.411459",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.166166,
            "range": "± 0.00748",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.180367,
            "range": "± 1.27708",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.698213,
            "range": "± 1.302373",
            "unit": "s",
            "extra": "runs=5/5 wall=9.820177s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "14a464e12319a240ab1c4e3943a54b55afdfc607",
          "message": "Merge pull request #233 from blooop/wayfinder/devlaunch-225\n\nQuote the ssh key path into GIT_SSH_COMMAND, and name a silent push failure",
          "timestamp": "2026-08-15T14:09:34+02:00",
          "tree_id": "9856040f61090cb546f2c1707cb5c59432508be3",
          "url": "https://github.com/blooop/devlaunch/commit/14a464e12319a240ab1c4e3943a54b55afdfc607"
        },
        "date": 1786795905703,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.353312,
            "range": "± 0.046592",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.358948,
            "range": "± 0.082656",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000937,
            "range": "± 0.00016",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.73721,
            "range": "± 0.094257",
            "unit": "s",
            "extra": "runs=5/5 wall=1.872694s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.31576,
            "range": "± 0.081118",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.546617,
            "range": "± 0.555333",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.314882,
            "range": "± 0.036765",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 6.915513,
            "range": "± 0.052778",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 12.097802,
            "range": "± 0.526295",
            "unit": "s",
            "extra": "runs=5/5 wall=12.234708s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "05500fbeda6a415167bb056120dec509aa350eb9",
          "message": "Merge pull request #235 from blooop/wayfinder/devlaunch-230\n\nPin the repair the migration's notice promises, at the seam that owes it",
          "timestamp": "2026-08-15T14:36:07+02:00",
          "tree_id": "bd3c2bfe0523e9c327a6e02be6215ab996fe7de2",
          "url": "https://github.com/blooop/devlaunch/commit/05500fbeda6a415167bb056120dec509aa350eb9"
        },
        "date": 1786797474615,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.188024,
            "range": "± 0.125375",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.221243,
            "range": "± 0.005049",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000629,
            "range": "± 0.0001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.410104,
            "range": "± 0.128754",
            "unit": "s",
            "extra": "runs=5/5 wall=1.539638s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.932962,
            "range": "± 0.076234",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.182016,
            "range": "± 0.055741",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.230473,
            "range": "± 0.00898",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.767725,
            "range": "± 0.054204",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.208307,
            "range": "± 0.11095",
            "unit": "s",
            "extra": "runs=5/5 wall=9.337609s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e77f25f366bad03bb95cfd301e118ce0841a533b",
          "message": "Merge pull request #278 from blooop/fix/bench-shared-pixi-cache-uid\n\nWiden the shared pixi cache for the container, so the bench can launch at all",
          "timestamp": "2026-08-20T18:51:52+01:00",
          "tree_id": "3bae3e669b664fdaea57586b1489b733fc64e850",
          "url": "https://github.com/blooop/devlaunch/commit/e77f25f366bad03bb95cfd301e118ce0841a533b"
        },
        "date": 1787248431693,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.247231,
            "range": "± 0.11465",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.325319,
            "range": "± 0.015994",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000602,
            "range": "± 0.00012",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.571797,
            "range": "± 0.112156",
            "unit": "s",
            "extra": "runs=5/5 wall=1.696735s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.298823,
            "range": "± 0.040942",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.294493,
            "range": "± 0.823938",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.339107,
            "range": "± 0.013364",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.24556,
            "range": "± 0.039372",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.04182,
            "range": "± 0.812851",
            "unit": "s",
            "extra": "runs=5/5 wall=10.171276s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ba98fad838e81fb16bff891c2baa0cbea6566a71",
          "message": "Merge pull request #280 from blooop/feat/prebuild-arm64-leg\n\nPublish the devcontainer prebuild for arm64 as well as amd64",
          "timestamp": "2026-08-20T18:52:01+01:00",
          "tree_id": "178fd4899b101c16089d670da1c4b2ef073d0ea4",
          "url": "https://github.com/blooop/devlaunch/commit/ba98fad838e81fb16bff891c2baa0cbea6566a71"
        },
        "date": 1787248543261,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.208955,
            "range": "± 0.130577",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.277971,
            "range": "± 0.006953",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000699,
            "range": "± 0.000052",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.490727,
            "range": "± 0.133296",
            "unit": "s",
            "extra": "runs=5/5 wall=1.616928s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.215735,
            "range": "± 0.093325",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.283106,
            "range": "± 0.527559",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.209385,
            "range": "± 0.022417",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.125483,
            "range": "± 0.149624",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.852546,
            "range": "± 0.633414",
            "unit": "s",
            "extra": "runs=5/5 wall=8.981326s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "54c21f79a16d9fab9cf84657d70a1b5ecb577af9",
          "message": "Merge pull request #272 from blooop/improve_readme\n\nOrder the README for human readers first, release 0.1.3",
          "timestamp": "2026-08-20T19:13:05+01:00",
          "tree_id": "0f68502737bedcb49256db1d4f457b8975fdb080",
          "url": "https://github.com/blooop/devlaunch/commit/54c21f79a16d9fab9cf84657d70a1b5ecb577af9"
        },
        "date": 1787249716675,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.174759,
            "range": "± 0.084999",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.292305,
            "range": "± 0.000884",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000506,
            "range": "± 0.000029",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.468009,
            "range": "± 0.085783",
            "unit": "s",
            "extra": "runs=5/5 wall=1.567855s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.143218,
            "range": "± 0.094419",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.657755,
            "range": "± 0.961168",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.51939,
            "range": "± 0.124408",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.690302,
            "range": "± 0.184543",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.987296,
            "range": "± 1.135719",
            "unit": "s",
            "extra": "runs=5/5 wall=9.093683s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "22291bd896441dd629d33008c3d436c7a6fd949d",
          "message": "Merge pull request #279 from blooop/docs/prebuild-hash-covers-the-recipe\n\nSay what the prebuild tag promises, instead of pinning claude-shim",
          "timestamp": "2026-08-20T19:17:19+01:00",
          "tree_id": "4268ed4a3cdcb3f729bc38fbda9dbb5a7f897e40",
          "url": "https://github.com/blooop/devlaunch/commit/22291bd896441dd629d33008c3d436c7a6fd949d"
        },
        "date": 1787249942713,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.009104,
            "range": "± 0.137192",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.234845,
            "range": "± 0.018127",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000724,
            "range": "± 0.000081",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.270165,
            "range": "± 0.140137",
            "unit": "s",
            "extra": "runs=5/5 wall=1.397795s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.067669,
            "range": "± 0.103616",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.072161,
            "range": "± 0.419065",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.236635,
            "range": "± 0.013415",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.887437,
            "range": "± 0.163915",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.314936,
            "range": "± 0.453837",
            "unit": "s",
            "extra": "runs=5/5 wall=8.449601s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "29f12b990fa54a95bb4a2b8b28bb1aba399d5f22",
          "message": "Merge pull request #281 from blooop/fix/devcontainer-pixi-reads-the-committed-lock\n\nPin the devcontainer's pixi to one that can read the committed lock",
          "timestamp": "2026-08-20T19:28:17+01:00",
          "tree_id": "0972e953a30078cf95f1975f5d547015cb281785",
          "url": "https://github.com/blooop/devlaunch/commit/29f12b990fa54a95bb4a2b8b28bb1aba399d5f22"
        },
        "date": 1787250623754,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.344592,
            "range": "± 0.026957",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.339421,
            "range": "± 0.009243",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000781,
            "range": "± 0.000109",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.68967,
            "range": "± 0.035277",
            "unit": "s",
            "extra": "runs=5/5 wall=1.818772s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.394976,
            "range": "± 0.492613",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.409311,
            "range": "± 0.598203",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.32023,
            "range": "± 0.143588",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.345452,
            "range": "± 0.222858",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.288833,
            "range": "± 0.563952",
            "unit": "s",
            "extra": "runs=5/5 wall=10.420328s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1b01ac2c138b03c7462a2d95b4a362624466fb2a",
          "message": "Merge pull request #277 from blooop/fix/tools-own-pixi-home\n\nInstall devlaunch's tools into a pixi home of its own",
          "timestamp": "2026-08-20T19:31:02+01:00",
          "tree_id": "3c67d696c184c2634f30c22066267384d6b6d5b1",
          "url": "https://github.com/blooop/devlaunch/commit/1b01ac2c138b03c7462a2d95b4a362624466fb2a"
        },
        "date": 1787250784153,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.403247,
            "range": "± 0.08176",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.33978,
            "range": "± 0.008904",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000692,
            "range": "± 0.000109",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.73655,
            "range": "± 0.087834",
            "unit": "s",
            "extra": "runs=5/5 wall=1.869381s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.277959,
            "range": "± 0.080368",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.590535,
            "range": "± 0.411546",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.337623,
            "range": "± 0.035383",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.366163,
            "range": "± 0.123632",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.581565,
            "range": "± 0.498779",
            "unit": "s",
            "extra": "runs=5/5 wall=9.719202s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9b16d90d85d839cb49854b992f8f59ae8b80d0ad",
          "message": "Merge pull request #284 from blooop/feat/rust-in-pixi-env\n\nPut the Rust toolchain in the pixi env",
          "timestamp": "2026-08-20T19:39:30+01:00",
          "tree_id": "70d9fc37bea6aef359b446e82cdc769888964ea5",
          "url": "https://github.com/blooop/devlaunch/commit/9b16d90d85d839cb49854b992f8f59ae8b80d0ad"
        },
        "date": 1787251291975,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.043892,
            "range": "± 0.02913",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.231101,
            "range": "± 0.012373",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000496,
            "range": "± 0.00006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.266053,
            "range": "± 0.035421",
            "unit": "s",
            "extra": "runs=5/5 wall=1.366647s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.019925,
            "range": "± 0.04068",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.67047,
            "range": "± 0.209234",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.230359,
            "range": "± 0.109143",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.262966,
            "range": "± 0.28248",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.165467,
            "range": "± 0.37425",
            "unit": "s",
            "extra": "runs=5/5 wall=8.269278s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3ac703882795862334fd614f6165681944a90918",
          "message": "Merge pull request #283 from blooop/longer_container_name\n\nWiden the workspace-id budget to 47, one inside devpod's fatal 48",
          "timestamp": "2026-08-20T19:42:22+01:00",
          "tree_id": "0edea619ed6807d9a054e139b0ade5e262d53845",
          "url": "https://github.com/blooop/devlaunch/commit/3ac703882795862334fd614f6165681944a90918"
        },
        "date": 1787251461630,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.234619,
            "range": "± 0.042298",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.269868,
            "range": "± 0.010741",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00065,
            "range": "± 0.000065",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.505972,
            "range": "± 0.043097",
            "unit": "s",
            "extra": "runs=5/5 wall=1.636654s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.091668,
            "range": "± 0.148948",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.321028,
            "range": "± 0.113127",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.369914,
            "range": "± 0.102951",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.233706,
            "range": "± 0.056336",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.196849,
            "range": "± 0.252837",
            "unit": "s",
            "extra": "runs=5/5 wall=9.325912s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f70a934694d5cd9e8ded80717bf9e8c9389020b6",
          "message": "Merge pull request #285 from blooop/release/0.3.0\n\nRelease 0.3.0",
          "timestamp": "2026-08-20T19:47:52+01:00",
          "tree_id": "68a6ea0254fe4dae6fdca00547a02a3f3ab475e3",
          "url": "https://github.com/blooop/devlaunch/commit/f70a934694d5cd9e8ded80717bf9e8c9389020b6"
        },
        "date": 1787251820872,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.207427,
            "range": "± 0.056479",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.29969,
            "range": "± 0.009161",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000501,
            "range": "± 0.000095",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.508254,
            "range": "± 0.06494",
            "unit": "s",
            "extra": "runs=5/5 wall=1.61702s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.191345,
            "range": "± 0.053771",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.705327,
            "range": "± 0.103714",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.534012,
            "range": "± 0.471781",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.69513,
            "range": "± 0.180031",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.276017,
            "range": "± 0.529505",
            "unit": "s",
            "extra": "runs=5/5 wall=9.3824s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1566c86189fd7ccdb3cc2408463e9ac4d3b77817",
          "message": "Merge pull request #286 from blooop/feat/dev-loop-rust-build\n\nDev loop: point dl-next and pixi run dl at the Rust build",
          "timestamp": "2026-08-20T20:16:27+01:00",
          "tree_id": "f700b2f5100c3e5fccbaeb8774667ba6e93dc1b7",
          "url": "https://github.com/blooop/devlaunch/commit/1566c86189fd7ccdb3cc2408463e9ac4d3b77817"
        },
        "date": 1787253535742,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.124697,
            "range": "± 0.167427",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.241049,
            "range": "± 0.009378",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00068,
            "range": "± 0.000137",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.367167,
            "range": "± 0.163424",
            "unit": "s",
            "extra": "runs=5/5 wall=1.472697s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.022576,
            "range": "± 0.092618",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.467301,
            "range": "± 0.396958",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.323941,
            "range": "± 0.112384",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.574547,
            "range": "± 0.142835",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.345077,
            "range": "± 0.43275",
            "unit": "s",
            "extra": "runs=5/5 wall=8.451071s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Austin Gregg-Smith",
            "username": "blooop",
            "email": "blooop@gmail.com"
          },
          "committer": {
            "name": "Austin Gregg-Smith",
            "username": "blooop",
            "email": "blooop@gmail.com"
          },
          "id": "03b7de255a1ed613b91b4a11eacc5e1444527312",
          "message": "style: ruff format the helper this branch added",
          "timestamp": "2026-08-22T20:36:44Z",
          "url": "https://github.com/blooop/devlaunch/commit/03b7de255a1ed613b91b4a11eacc5e1444527312"
        },
        "date": 1787431211585,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.066013,
            "range": "± 0.073134",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.257669,
            "range": "± 0.012797",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000011",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.324556,
            "range": "± 0.085584",
            "unit": "s",
            "extra": "runs=5/5 wall=1.326504s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.037222,
            "range": "± 0.091535",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.93904,
            "range": "± 0.845921",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.167389,
            "range": "± 0.006458",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.819403,
            "range": "± 0.082416",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.954458,
            "range": "± 0.935448",
            "unit": "s",
            "extra": "runs=5/5 wall=9.956495s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3ae4d49cb276c125d9589a6e7b1b13a642e4bab5",
          "message": "Merge pull request #373 from blooop/fix/bench-devpod-on-path\n\nPut devpod on the PATH the bench runs `dl` from",
          "timestamp": "2026-08-22T21:40:52+01:00",
          "tree_id": "a9cc8ffec18be46797083b2e76a3080db6c74275",
          "url": "https://github.com/blooop/devlaunch/commit/3ae4d49cb276c125d9589a6e7b1b13a642e4bab5"
        },
        "date": 1787431427562,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.225155,
            "range": "± 0.056097",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.273206,
            "range": "± 0.053553",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.493477,
            "range": "± 0.079493",
            "unit": "s",
            "extra": "runs=5/5 wall=1.495591s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.212914,
            "range": "± 1.299796",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.132643,
            "range": "± 0.429956",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.191582,
            "range": "± 0.002743",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.267902,
            "range": "± 0.113942",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.929171,
            "range": "± 1.545492",
            "unit": "s",
            "extra": "runs=5/5 wall=9.931434s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7ec950b5f2a2317ec8019e6c9e3483ab05beffd7",
          "message": "Merge pull request #374 from blooop/hostname\n\nDrop the identity suffix from the container hostname",
          "timestamp": "2026-08-23T16:16:16+01:00",
          "tree_id": "754acdbd10ec138e2dbb32f328b86bb4ea595903",
          "url": "https://github.com/blooop/devlaunch/commit/7ec950b5f2a2317ec8019e6c9e3483ab05beffd7"
        },
        "date": 1787498347761,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.048359,
            "range": "± 0.119648",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.25137,
            "range": "± 0.017982",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000037,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.332451,
            "range": "± 0.126863",
            "unit": "s",
            "extra": "runs=5/5 wall=1.334329s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.038027,
            "range": "± 0.068524",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.876367,
            "range": "± 0.608995",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.167872,
            "range": "± 0.033092",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.283974,
            "range": "± 0.078949",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.379387,
            "range": "± 0.709071",
            "unit": "s",
            "extra": "runs=5/5 wall=8.381331s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5eba6a7fba85548d9cc27242736f778a5dc556b0",
          "message": "Merge pull request #375 from blooop/release/0.11.0\n\nRelease 0.11.0",
          "timestamp": "2026-08-23T16:39:54+01:00",
          "tree_id": "1514a882cca697dcfd6ca55936113c89181fe8be",
          "url": "https://github.com/blooop/devlaunch/commit/5eba6a7fba85548d9cc27242736f778a5dc556b0"
        },
        "date": 1787499760757,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.143587,
            "range": "± 0.142233",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.262155,
            "range": "± 0.039103",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.40408,
            "range": "± 0.170702",
            "unit": "s",
            "extra": "runs=5/5 wall=1.406314s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.079932,
            "range": "± 0.091805",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.862024,
            "range": "± 0.505405",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.164534,
            "range": "± 0.006226",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.89353,
            "range": "± 0.071819",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.024885,
            "range": "± 0.509878",
            "unit": "s",
            "extra": "runs=5/5 wall=9.026954s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "08ee96557154f623afedbca7fdd33158cfb7126b",
          "message": "Merge pull request #376 from blooop/remove-herdr\n\nRemove herdr agent state; release 0.12.0",
          "timestamp": "2026-08-23T18:09:41+01:00",
          "tree_id": "dbaaea987f3864afa27054fe8ec1a09e1570e89a",
          "url": "https://github.com/blooop/devlaunch/commit/08ee96557154f623afedbca7fdd33158cfb7126b"
        },
        "date": 1787505154622,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.119422,
            "range": "± 0.069053",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.315073,
            "range": "± 0.074504",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.400626,
            "range": "± 0.138766",
            "unit": "s",
            "extra": "runs=5/5 wall=1.402868s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.144057,
            "range": "± 0.063738",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.937471,
            "range": "± 0.445642",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.174436,
            "range": "± 0.00499",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.876295,
            "range": "± 0.107034",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.25153,
            "range": "± 0.405334",
            "unit": "s",
            "extra": "runs=5/5 wall=9.25348s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "94cb7d9d22f518e0d773c31b73abe8f2aebd30ec",
          "message": "Merge pull request #365 from blooop/workflow_docs\n\ndocs: a Quickstart, with four demo GIFs on the front page",
          "timestamp": "2026-08-23T18:52:12+01:00",
          "tree_id": "bd1a95ecc3ef7ffeab055727a2d65e94baed14df",
          "url": "https://github.com/blooop/devlaunch/commit/94cb7d9d22f518e0d773c31b73abe8f2aebd30ec"
        },
        "date": 1787507701207,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.114427,
            "range": "± 0.089175",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.263145,
            "range": "± 0.006838",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.385375,
            "range": "± 0.088594",
            "unit": "s",
            "extra": "runs=5/5 wall=1.387513s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.080147,
            "range": "± 0.065926",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.977669,
            "range": "± 0.075849",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.17678,
            "range": "± 0.008969",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.063873,
            "range": "± 0.232645",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.373259,
            "range": "± 0.21144",
            "unit": "s",
            "extra": "runs=5/5 wall=9.376441s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "740757880a1a45e88d784f723eb1436b68ed53ee",
          "message": "Merge pull request #342 from blooop/wayfinder/devlaunch-341\n\nDrop the unused assert_cmd dev-dependency",
          "timestamp": "2026-08-23T22:37:08+01:00",
          "tree_id": "37f6e50531cc7f0d186cdbbd9eeeaffda7d8871a",
          "url": "https://github.com/blooop/devlaunch/commit/740757880a1a45e88d784f723eb1436b68ed53ee"
        },
        "date": 1787521213889,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.375568,
            "range": "± 0.182743",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.291908,
            "range": "± 0.012962",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.66097,
            "range": "± 0.184722",
            "unit": "s",
            "extra": "runs=5/5 wall=1.663162s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.301306,
            "range": "± 0.135221",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.132882,
            "range": "± 0.07382",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.336532,
            "range": "± 0.015874",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.587714,
            "range": "± 0.166075",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.314238,
            "range": "± 0.220816",
            "unit": "s",
            "extra": "runs=5/5 wall=10.316679s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "38da65019f6488547a9eca4ba1282d44c3251e31",
          "message": "Merge pull request #356 from blooop/wayfinder/devlaunch-307\n\nDelete the never-implemented worktree-backend docs, and guard README against --help",
          "timestamp": "2026-08-23T22:46:31+01:00",
          "tree_id": "7b673da39429fee1661c710b1fe8a506f768048d",
          "url": "https://github.com/blooop/devlaunch/commit/38da65019f6488547a9eca4ba1282d44c3251e31"
        },
        "date": 1787521766685,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.121231,
            "range": "± 0.107643",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.241711,
            "range": "± 0.018994",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000045,
            "range": "± 0.000013",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.377656,
            "range": "± 0.106552",
            "unit": "s",
            "extra": "runs=5/5 wall=1.380191s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.059566,
            "range": "± 0.061791",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.946321,
            "range": "± 0.7909",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.225167,
            "range": "± 0.007103",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.632006,
            "range": "± 0.050622",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.907874,
            "range": "± 0.77789",
            "unit": "s",
            "extra": "runs=5/5 wall=9.910301s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "13a69643f1c9b96d5e6a4d137a79d50894ab4cf5",
          "message": "Merge pull request #345 from blooop/wayfinder/devlaunch-315\n\nSingle-copy the JSON escaper and the shell quote",
          "timestamp": "2026-08-23T22:58:17+01:00",
          "tree_id": "2486735881983a30c9e4d7c810cd6718126a6d6c",
          "url": "https://github.com/blooop/devlaunch/commit/13a69643f1c9b96d5e6a4d137a79d50894ab4cf5"
        },
        "date": 1787522472810,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.217624,
            "range": "± 0.055126",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.282422,
            "range": "± 0.013585",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.522043,
            "range": "± 0.061508",
            "unit": "s",
            "extra": "runs=5/5 wall=1.523875s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.19365,
            "range": "± 0.276025",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.654598,
            "range": "± 0.120222",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.314535,
            "range": "± 0.004778",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.307496,
            "range": "± 0.094845",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.609864,
            "range": "± 0.210032",
            "unit": "s",
            "extra": "runs=5/5 wall=9.612418s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2a6ad4988acde3363c43361fa44fb8bfa76b8767",
          "message": "Merge pull request #351 from blooop/wayfinder/devlaunch-311\n\nGuard dl.bash's tables against the grammar, and complete the five missing flags",
          "timestamp": "2026-08-23T23:10:16+01:00",
          "tree_id": "be4bd903391cc80412b526cd4e2d101057b32910",
          "url": "https://github.com/blooop/devlaunch/commit/2a6ad4988acde3363c43361fa44fb8bfa76b8767"
        },
        "date": 1787523193842,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.242254,
            "range": "± 0.172307",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.302253,
            "range": "± 0.042182",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.567578,
            "range": "± 0.151345",
            "unit": "s",
            "extra": "runs=5/5 wall=1.569827s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.258446,
            "range": "± 0.136997",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.121731,
            "range": "± 0.564129",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.193253,
            "range": "± 0.010827",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.424928,
            "range": "± 0.091266",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.222576,
            "range": "± 0.559665",
            "unit": "s",
            "extra": "runs=5/5 wall=10.22498s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a0c0ba294237ff4d9c6cafa730bde4787b503f11",
          "message": "Merge pull request #353 from blooop/wayfinder/devlaunch-310\n\nFix --ignore-not-found and drive one conformance corpus through both devpod fakes",
          "timestamp": "2026-08-23T23:20:25+01:00",
          "tree_id": "f93ed424b1cb9154aa132149d084a430d772cf61",
          "url": "https://github.com/blooop/devlaunch/commit/a0c0ba294237ff4d9c6cafa730bde4787b503f11"
        },
        "date": 1787523787547,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.144861,
            "range": "± 0.071026",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.244039,
            "range": "± 0.015448",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000038,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.398544,
            "range": "± 0.079672",
            "unit": "s",
            "extra": "runs=5/5 wall=1.400544s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.889179,
            "range": "± 0.041861",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.912581,
            "range": "± 0.150211",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.163873,
            "range": "± 0.008213",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.265157,
            "range": "± 0.097258",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.218919,
            "range": "± 0.250631",
            "unit": "s",
            "extra": "runs=5/5 wall=8.220865s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e4d701d0d53b1140fa2ad5e28b847db8dd94db17",
          "message": "Merge pull request #343 from blooop/wayfinder/devlaunch-302\n\nFix the capture and session timeout hang",
          "timestamp": "2026-08-23T23:51:41+01:00",
          "tree_id": "3a5f9ac70deaf161a1f359e6a6c9ae38a558264f",
          "url": "https://github.com/blooop/devlaunch/commit/e4d701d0d53b1140fa2ad5e28b847db8dd94db17"
        },
        "date": 1787525689213,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.423192,
            "range": "± 0.284778",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.383138,
            "range": "± 0.078281",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000055,
            "range": "± 0.000009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.769334,
            "range": "± 0.359239",
            "unit": "s",
            "extra": "runs=5/5 wall=1.771748s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.31751,
            "range": "± 0.043142",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.242019,
            "range": "± 0.465131",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.309304,
            "range": "± 0.018229",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.430719,
            "range": "± 0.155407",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.423415,
            "range": "± 0.381379",
            "unit": "s",
            "extra": "runs=5/5 wall=10.426308s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fb8b3407eb2db333ae956fb939fce1d29b018322",
          "message": "Merge pull request #348 from blooop/wayfinder/devlaunch-304\n\nSIGTERM and SIGHUP run the SIGINT drain",
          "timestamp": "2026-08-24T00:08:24+01:00",
          "tree_id": "ad6a3403e2d20995d47027077a70508599fbeaca",
          "url": "https://github.com/blooop/devlaunch/commit/fb8b3407eb2db333ae956fb939fce1d29b018322"
        },
        "date": 1787526680363,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.079374,
            "range": "± 0.150345",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.261282,
            "range": "± 0.021697",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000039,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.356114,
            "range": "± 0.156516",
            "unit": "s",
            "extra": "runs=5/5 wall=1.358023s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.982178,
            "range": "± 0.114421",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.292031,
            "range": "± 0.526884",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.189861,
            "range": "± 0.037494",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.745183,
            "range": "± 0.382795",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.362816,
            "range": "± 0.588977",
            "unit": "s",
            "extra": "runs=5/5 wall=9.364781s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a5f7ed8aa7f27cead9a7e476004a9e1b6a4abfb5",
          "message": "Merge pull request #347 from blooop/wayfinder/devlaunch-338\n\nSplit the API snapshots: runner crate, api-vs-rest",
          "timestamp": "2026-08-24T00:49:35+01:00",
          "tree_id": "cf6fae91ce7c70ef138e292592b9d142f220b2f0",
          "url": "https://github.com/blooop/devlaunch/commit/a5f7ed8aa7f27cead9a7e476004a9e1b6a4abfb5"
        },
        "date": 1787529174518,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.141909,
            "range": "± 0.118734",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.290027,
            "range": "± 0.0207",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000032,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.409449,
            "range": "± 0.123023",
            "unit": "s",
            "extra": "runs=5/5 wall=1.411666s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.023177,
            "range": "± 0.045519",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.265805,
            "range": "± 0.287117",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.27932,
            "range": "± 0.069137",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.79123,
            "range": "± 0.283627",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.736822,
            "range": "± 0.454984",
            "unit": "s",
            "extra": "runs=5/5 wall=9.738888s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "217f253b02ee16ef564662985f54268ef431f3fb",
          "message": "Merge pull request #380 from blooop/fix/picker-distinctness-ignores-padding\n\nWhether two picker rows collide cannot depend on a third row's width",
          "timestamp": "2026-08-24T13:45:38+01:00",
          "tree_id": "4bb95b10a05f0e26cb3e5eb02aec230e3aa4bd9a",
          "url": "https://github.com/blooop/devlaunch/commit/217f253b02ee16ef564662985f54268ef431f3fb"
        },
        "date": 1787575724098,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.890921,
            "range": "± 0.03846",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.256266,
            "range": "± 0.029044",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000029,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.152189,
            "range": "± 0.066",
            "unit": "s",
            "extra": "runs=5/5 wall=1.154154s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.96419,
            "range": "± 0.046161",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.10476,
            "range": "± 0.114201",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.25444,
            "range": "± 0.017758",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.409074,
            "range": "± 0.068799",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.805602,
            "range": "± 0.154691",
            "unit": "s",
            "extra": "runs=5/5 wall=8.807958s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "943ec2d9fb6a8ac4a08e5886ea081c2d06d0cdd6",
          "message": "Merge pull request #382 from blooop/fix/verdict-cache-remembers-its-switches\n\nThe verdict cache remembers which switches the pass ran under",
          "timestamp": "2026-08-24T13:47:49+01:00",
          "tree_id": "a7063fa6f69961109eaa87c4fffb003d14ef1b1e",
          "url": "https://github.com/blooop/devlaunch/commit/943ec2d9fb6a8ac4a08e5886ea081c2d06d0cdd6"
        },
        "date": 1787575913380,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.358819,
            "range": "± 0.138535",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.326747,
            "range": "± 0.002438",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00004,
            "range": "± 0.000017",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.687763,
            "range": "± 0.137797",
            "unit": "s",
            "extra": "runs=5/5 wall=1.689819s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.246835,
            "range": "± 0.086128",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.089709,
            "range": "± 0.579951",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.359993,
            "range": "± 0.015223",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.27946,
            "range": "± 0.113224",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.774055,
            "range": "± 0.47114",
            "unit": "s",
            "extra": "runs=5/5 wall=10.776282s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d1d3f7d894ba6609634c6cc3c21dcd5b3a0b4daa",
          "message": "Merge pull request #383 from blooop/fix/chezmoi-recovery-cannot-destroy-recovery\n\nThe chezmoi recovery can no longer destroy what it recovers",
          "timestamp": "2026-08-24T13:49:00+01:00",
          "tree_id": "fa5a96c9f6108a554f2d84c12d497b9b67deacb3",
          "url": "https://github.com/blooop/devlaunch/commit/d1d3f7d894ba6609634c6cc3c21dcd5b3a0b4daa"
        },
        "date": 1787576104118,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.261645,
            "range": "± 0.109423",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.335855,
            "range": "± 0.010642",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.615717,
            "range": "± 0.10835",
            "unit": "s",
            "extra": "runs=5/5 wall=1.61775s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.352331,
            "range": "± 0.080063",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.238841,
            "range": "± 0.684005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.334583,
            "range": "± 0.005231",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.290793,
            "range": "± 0.089921",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.081518,
            "range": "± 0.677624",
            "unit": "s",
            "extra": "runs=5/5 wall=10.083996s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "96e50507a1a252cb2ae1de4297eafebe2a53cea3",
          "message": "Merge pull request #384 from blooop/release/0.13.0\n\nRelease 0.13.0",
          "timestamp": "2026-08-24T13:57:08+01:00",
          "tree_id": "19c372b89c5302d095066f8a0bcb7d615965b218",
          "url": "https://github.com/blooop/devlaunch/commit/96e50507a1a252cb2ae1de4297eafebe2a53cea3"
        },
        "date": 1787576422651,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.269894,
            "range": "± 0.134167",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.329194,
            "range": "± 0.003217",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000038",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.595964,
            "range": "± 0.135205",
            "unit": "s",
            "extra": "runs=5/5 wall=1.598132s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.277876,
            "range": "± 0.054354",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.177006,
            "range": "± 0.969114",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.329087,
            "range": "± 0.006762",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.255702,
            "range": "± 0.223597",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.963734,
            "range": "± 1.163843",
            "unit": "s",
            "extra": "runs=5/5 wall=10.966358s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a8940e64f6cb1d7c5c003fff5cac7b79192e8d11",
          "message": "Merge pull request #378 from blooop/fix/external-review-quota-guard\n\nCI fails when the external reviewer did not actually review",
          "timestamp": "2026-08-24T14:04:16+01:00",
          "tree_id": "ecb704dd3a4178faf1e1cc4928f6f6b976d966ff",
          "url": "https://github.com/blooop/devlaunch/commit/a8940e64f6cb1d7c5c003fff5cac7b79192e8d11"
        },
        "date": 1787576827836,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.120416,
            "range": "± 0.032858",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.281514,
            "range": "± 0.011159",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00004,
            "range": "± 0",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.416653,
            "range": "± 0.030257",
            "unit": "s",
            "extra": "runs=5/5 wall=1.418745s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.11661,
            "range": "± 0.068499",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.04089,
            "range": "± 0.57651",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.178071,
            "range": "± 0.005834",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.86037,
            "range": "± 0.176034",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.547118,
            "range": "± 0.488166",
            "unit": "s",
            "extra": "runs=5/5 wall=9.549271s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9392779bab3f5ad86b3280842195e51a71caceb4",
          "message": "Merge pull request #385 from blooop/fix/self-review-satisfies-the-gate\n\nThe review gate asks whether the code was reviewed, not whether Sourcery answered",
          "timestamp": "2026-08-24T15:34:28+01:00",
          "tree_id": "07680921b7adc9afa3a0110e6387ab435a0bf994",
          "url": "https://github.com/blooop/devlaunch/commit/9392779bab3f5ad86b3280842195e51a71caceb4"
        },
        "date": 1787582240773,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.02854,
            "range": "± 0.111413",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.245777,
            "range": "± 0.051928",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000039,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.291882,
            "range": "± 0.10672",
            "unit": "s",
            "extra": "runs=5/5 wall=1.293681s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.041866,
            "range": "± 0.136569",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.082071,
            "range": "± 0.501487",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.232223,
            "range": "± 0.027319",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.528685,
            "range": "± 0.30802",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.397994,
            "range": "± 0.527692",
            "unit": "s",
            "extra": "runs=5/5 wall=9.401086s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "57955a3e61f56abd9c46394249092b949de717f1",
          "message": "Merge pull request #386 from blooop/docs/unslop-readme\n\ndocs: make the README readable — cut 24k words to 2.5k, move reference into docs/",
          "timestamp": "2026-08-24T18:25:29+01:00",
          "tree_id": "cda7c1019448485dae6cad6fb8f1886375a7ee3d",
          "url": "https://github.com/blooop/devlaunch/commit/57955a3e61f56abd9c46394249092b949de717f1"
        },
        "date": 1787592519987,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.299615,
            "range": "± 0.067332",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.33294,
            "range": "± 0.010115",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.650934,
            "range": "± 0.068004",
            "unit": "s",
            "extra": "runs=5/5 wall=1.653221s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.271671,
            "range": "± 0.078385",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.281983,
            "range": "± 0.533595",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.371462,
            "range": "± 0.043761",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.239003,
            "range": "± 0.172209",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.634582,
            "range": "± 0.456844",
            "unit": "s",
            "extra": "runs=5/5 wall=10.636864s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "738918b2d4fa6c22fd4ec60317d2515fdabf9524",
          "message": "Merge pull request #414 from blooop/fix/aid-pty-flake\n\nA paste the test delivers in two writes is not a paste",
          "timestamp": "2026-08-25T12:07:57+01:00",
          "tree_id": "c276654ed05157010bf1d6fa5fb1eeebf6aee878",
          "url": "https://github.com/blooop/devlaunch/commit/738918b2d4fa6c22fd4ec60317d2515fdabf9524"
        },
        "date": 1787656271108,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.339195,
            "range": "± 0.079497",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.347564,
            "range": "± 0.005564",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.682475,
            "range": "± 0.082554",
            "unit": "s",
            "extra": "runs=5/5 wall=1.68483s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.409129,
            "range": "± 0.10188",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.370125,
            "range": "± 0.567316",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.250727,
            "range": "± 0.047278",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.393702,
            "range": "± 0.168251",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.659688,
            "range": "± 0.597768",
            "unit": "s",
            "extra": "runs=5/5 wall=10.661998s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "449cae2f71b67c4c28cf3ef17523fddb4013cc9b",
          "message": "Merge pull request #430 from blooop/test/liveness-pins\n\nPin the launch shapes that had no liveness pin",
          "timestamp": "2026-08-25T12:17:16+01:00",
          "tree_id": "f2f42c8dead394bf308d1bec8d5bf254d9d05885",
          "url": "https://github.com/blooop/devlaunch/commit/449cae2f71b67c4c28cf3ef17523fddb4013cc9b"
        },
        "date": 1787656808864,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.14132,
            "range": "± 0.021409",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.270633,
            "range": "± 0.00954",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.407986,
            "range": "± 0.027507",
            "unit": "s",
            "extra": "runs=5/5 wall=1.410185s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.17526,
            "range": "± 0.164747",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.948292,
            "range": "± 0.901935",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.168549,
            "range": "± 0.010699",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.769542,
            "range": "± 0.092341",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.875438,
            "range": "± 0.960211",
            "unit": "s",
            "extra": "runs=5/5 wall=9.877345s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c978b937a62a44e70e5a12b716589a4df0d7b3e1",
          "message": "Merge pull request #415 from blooop/docs/runner-seam-and-trips\n\nSay what Trips is, replace the Runner impl count with the shape, and guard the count",
          "timestamp": "2026-08-25T12:25:55+01:00",
          "tree_id": "fbfee37a8f5012588319f2b6ad2a229a8e6db88c",
          "url": "https://github.com/blooop/devlaunch/commit/c978b937a62a44e70e5a12b716589a4df0d7b3e1"
        },
        "date": 1787657333609,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.235621,
            "range": "± 0.074737",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.274457,
            "range": "± 0.098336",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.547207,
            "range": "± 0.151296",
            "unit": "s",
            "extra": "runs=5/5 wall=1.549469s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.116446,
            "range": "± 0.202843",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.145231,
            "range": "± 0.837693",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.175381,
            "range": "± 0.007679",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.995922,
            "range": "± 0.048867",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.631189,
            "range": "± 0.741985",
            "unit": "s",
            "extra": "runs=5/5 wall=9.633474s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c437fc7aace905a9399bb1252a40da749d327c42",
          "message": "Merge pull request #407 from blooop/fix_arch\n\nDEVLAUNCH_NO_TTY has one reading again, not two",
          "timestamp": "2026-08-25T12:44:35+01:00",
          "tree_id": "c909cc883ffe15a5f7563bced83c600f9b3e37ab",
          "url": "https://github.com/blooop/devlaunch/commit/c437fc7aace905a9399bb1252a40da749d327c42"
        },
        "date": 1787658459303,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.025304,
            "range": "± 0.126819",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.249128,
            "range": "± 0.065693",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000024,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.241931,
            "range": "± 0.187697",
            "unit": "s",
            "extra": "runs=5/5 wall=1.243597s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.99249,
            "range": "± 0.095734",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.024598,
            "range": "± 0.418456",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.298827,
            "range": "± 0.02904",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.965253,
            "range": "± 0.153088",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.340717,
            "range": "± 0.356253",
            "unit": "s",
            "extra": "runs=5/5 wall=8.34285s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6ce6bdb196e5451db3392c1052b8f7ab4fb678fb",
          "message": "Merge pull request #413 from blooop/fix/aid-agent-env\n\nAn undecodable DEVLAUNCH_AID_AGENT is a name to refuse, not an unset variable",
          "timestamp": "2026-08-25T13:01:07+01:00",
          "tree_id": "aeb69bcfdabe378448fe8eea2c1f28dbe86ae299",
          "url": "https://github.com/blooop/devlaunch/commit/6ce6bdb196e5451db3392c1052b8f7ab4fb678fb"
        },
        "date": 1787659449517,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.224163,
            "range": "± 0.045526",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.27277,
            "range": "± 0.022736",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000059,
            "range": "± 0.000023",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.499182,
            "range": "± 0.063305",
            "unit": "s",
            "extra": "runs=5/5 wall=1.501516s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.155957,
            "range": "± 1.01111",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.074071,
            "range": "± 0.436484",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.180347,
            "range": "± 0.008686",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.012403,
            "range": "± 0.128034",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.412117,
            "range": "± 1.55301",
            "unit": "s",
            "extra": "runs=5/5 wall=9.41437s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a17e03064d224bda744c8ddd79cbef1727ebe982",
          "message": "Merge pull request #429 from blooop/fix/git-refusal-classification\n\nA git refusal is read once, where git's words already are",
          "timestamp": "2026-08-25T13:12:51+01:00",
          "tree_id": "92db474a886e430eac14fb1cd5a013200d77197d",
          "url": "https://github.com/blooop/devlaunch/commit/a17e03064d224bda744c8ddd79cbef1727ebe982"
        },
        "date": 1787660147625,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.094243,
            "range": "± 0.129203",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.26399,
            "range": "± 0.008964",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000035",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.35855,
            "range": "± 0.129217",
            "unit": "s",
            "extra": "runs=5/5 wall=1.360732s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.127623,
            "range": "± 0.029076",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.952419,
            "range": "± 0.715434",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.185441,
            "range": "± 0.010215",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.827985,
            "range": "± 0.109937",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.068231,
            "range": "± 0.644297",
            "unit": "s",
            "extra": "runs=5/5 wall=10.073026s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8fc5abcba4e528a37c1b7777b9968ffaeb6b36c9",
          "message": "Merge pull request #440 from blooop/wayfinder/devlaunch-436\n\nfix: put claude's title suppression where every session reads it",
          "timestamp": "2026-08-25T13:20:24+01:00",
          "tree_id": "28c862e22258a036a36a2f39788d51af9bd0eaa0",
          "url": "https://github.com/blooop/devlaunch/commit/8fc5abcba4e528a37c1b7777b9968ffaeb6b36c9"
        },
        "date": 1787660616575,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.371408,
            "range": "± 0.024368",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.350152,
            "range": "± 0.081494",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.721009,
            "range": "± 0.099336",
            "unit": "s",
            "extra": "runs=5/5 wall=1.723144s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.36459,
            "range": "± 0.075111",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.134434,
            "range": "± 0.57335",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.273504,
            "range": "± 0.014713",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.28941,
            "range": "± 0.028763",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.923385,
            "range": "± 0.54202",
            "unit": "s",
            "extra": "runs=5/5 wall=10.925679s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "60983562033740ad8c26193e1e8c7e629b5dfc29",
          "message": "Merge pull request #443 from blooop/release/0.14.0\n\nRelease 0.14.0",
          "timestamp": "2026-08-25T13:25:52+01:00",
          "tree_id": "9091a6697a9ef816fa89836ac14996660f2fe79a",
          "url": "https://github.com/blooop/devlaunch/commit/60983562033740ad8c26193e1e8c7e629b5dfc29"
        },
        "date": 1787660959222,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.099855,
            "range": "± 0.159664",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.233384,
            "range": "± 0.045677",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000025,
            "range": "± 0.000017",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.351647,
            "range": "± 0.15258",
            "unit": "s",
            "extra": "runs=5/5 wall=1.353197s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.975662,
            "range": "± 0.413189",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.973697,
            "range": "± 0.621676",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.326913,
            "range": "± 0.123037",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.257512,
            "range": "± 0.392677",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.725918,
            "range": "± 0.753123",
            "unit": "s",
            "extra": "runs=5/5 wall=9.727932s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "095429de8557ff5cc53699b53992d43a03af22f1",
          "message": "Merge pull request #428 from blooop/refactor/metadata-update-closures\n\nA field change no longer crosses the metadata seam",
          "timestamp": "2026-08-25T13:30:51+01:00",
          "tree_id": "8a97d89e9e8e60eea2efdf74adb4af24307c62f2",
          "url": "https://github.com/blooop/devlaunch/commit/095429de8557ff5cc53699b53992d43a03af22f1"
        },
        "date": 1787661237979,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.40346,
            "range": "± 0.138364",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.340641,
            "range": "± 0.150882",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.86888,
            "range": "± 0.168099",
            "unit": "s",
            "extra": "runs=5/5 wall=1.871149s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.305009,
            "range": "± 0.080994",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.906495,
            "range": "± 0.430566",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.356843,
            "range": "± 0.010256",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.32465,
            "range": "± 0.131074",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.862738,
            "range": "± 0.466087",
            "unit": "s",
            "extra": "runs=5/5 wall=10.865098s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2aa9602b37826e71bf83b349041aa6ddab040f0c",
          "message": "Merge pull request #427 from blooop/refactor/devpod-home-adapter\n\ndevpod's on-disk layout gets the module it was missing",
          "timestamp": "2026-08-25T13:52:03+01:00",
          "tree_id": "5d2de5d61e749caadd68085c5d9813b0160255e8",
          "url": "https://github.com/blooop/devlaunch/commit/2aa9602b37826e71bf83b349041aa6ddab040f0c"
        },
        "date": 1787662549290,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.310614,
            "range": "± 0.148566",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.315169,
            "range": "± 0.032456",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00004,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.695075,
            "range": "± 0.154516",
            "unit": "s",
            "extra": "runs=5/5 wall=1.697237s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.199035,
            "range": "± 1.272621",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.325112,
            "range": "± 0.833431",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.350114,
            "range": "± 0.021396",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.122083,
            "range": "± 0.183459",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.662446,
            "range": "± 1.287861",
            "unit": "s",
            "extra": "runs=5/5 wall=10.664889s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1ab64d8c39b7ec1d31f963288291ab0ea419b3af",
          "message": "Merge pull request #433 from blooop/fix/ssh-config-path\n\ndl looks for devpod's ssh config where devpod writes it",
          "timestamp": "2026-08-25T14:08:59+01:00",
          "tree_id": "a8498fc967a318f8a6a29ba5478337a88de696ea",
          "url": "https://github.com/blooop/devlaunch/commit/1ab64d8c39b7ec1d31f963288291ab0ea419b3af"
        },
        "date": 1787663526531,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.326409,
            "range": "± 0.060738",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.333331,
            "range": "± 0.005013",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000027,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.66063,
            "range": "± 0.059775",
            "unit": "s",
            "extra": "runs=5/5 wall=1.662748s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.326974,
            "range": "± 0.067749",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.245137,
            "range": "± 0.196003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.368283,
            "range": "± 0.014671",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.333234,
            "range": "± 0.083501",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.32461,
            "range": "± 0.150084",
            "unit": "s",
            "extra": "runs=5/5 wall=10.3265s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e96631db4a5b40d9541d3b7dbe6ff4e5c393eb0e",
          "message": "Merge pull request #425 from blooop/feat/zellij-opt-in\n\nGate the zellij stage on DEVLAUNCH_ZELLIJ; retire DEVLAUNCH_NO_ZELLIJ",
          "timestamp": "2026-08-25T14:30:49+01:00",
          "tree_id": "a68170b233250cdad31daba43be338c55df1206c",
          "url": "https://github.com/blooop/devlaunch/commit/e96631db4a5b40d9541d3b7dbe6ff4e5c393eb0e"
        },
        "date": 1787664808710,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.332854,
            "range": "± 0.184719",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.302908,
            "range": "± 0.033659",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.701384,
            "range": "± 0.190458",
            "unit": "s",
            "extra": "runs=5/5 wall=1.703527s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.174477,
            "range": "± 0.06008",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.967279,
            "range": "± 0.090221",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.207786,
            "range": "± 0.45827",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.626925,
            "range": "± 0.190619",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.103508,
            "range": "± 0.546815",
            "unit": "s",
            "extra": "runs=5/5 wall=8.105695s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ce37869129b90013df816c36cf16e62add3492ba",
          "message": "Merge pull request #449 from blooop/branchlength\n\nOne name for a workspace, 47 chars, everywhere (0.15.0)",
          "timestamp": "2026-08-25T16:29:29+01:00",
          "tree_id": "5d7448416a1a5a77960b11baa0e1ee78c66870ac",
          "url": "https://github.com/blooop/devlaunch/commit/ce37869129b90013df816c36cf16e62add3492ba"
        },
        "date": 1787671938989,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.223335,
            "range": "± 0.089733",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.260446,
            "range": "± 0.026954",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000051,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.493167,
            "range": "± 0.100357",
            "unit": "s",
            "extra": "runs=5/5 wall=1.495721s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.163567,
            "range": "± 0.08679",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.008595,
            "range": "± 0.449121",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.266899,
            "range": "± 0.06416",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.758891,
            "range": "± 0.305293",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.249595,
            "range": "± 0.415049",
            "unit": "s",
            "extra": "runs=5/5 wall=8.251789s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1f5c07514d5f568af806e8647606fc21724c8b31",
          "message": "Merge pull request #466 from blooop/docs/compose-network-address-pools\n\nDocument the address-pool ceiling a compose workspace launch hits",
          "timestamp": "2026-08-25T17:41:09+01:00",
          "tree_id": "5a426efc1cb067bf2e0dc3b99d6c7bf7fcbf489f",
          "url": "https://github.com/blooop/devlaunch/commit/1f5c07514d5f568af806e8647606fc21724c8b31"
        },
        "date": 1787676238921,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.189276,
            "range": "± 0.057443",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.275533,
            "range": "± 0.020157",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.449192,
            "range": "± 0.057829",
            "unit": "s",
            "extra": "runs=5/5 wall=1.451398s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.211765,
            "range": "± 0.085977",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.280544,
            "range": "± 0.486762",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.834531,
            "range": "± 0.431907",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.333519,
            "range": "± 0.171068",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.422443,
            "range": "± 0.609704",
            "unit": "s",
            "extra": "runs=5/5 wall=9.424536s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "90702b570cdf84c6f2417acc6124e9428c95a035",
          "message": "Merge pull request #457 from blooop/rm_cmd\n\nName the workspace a delete is removing, and release 0.16.0",
          "timestamp": "2026-08-25T17:55:52+01:00",
          "tree_id": "fc2c577ba36b5bee65fd73fea05d7cedbb5cb10b",
          "url": "https://github.com/blooop/devlaunch/commit/90702b570cdf84c6f2417acc6124e9428c95a035"
        },
        "date": 1787677131679,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.349641,
            "range": "± 0.09187",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.322571,
            "range": "± 0.005883",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.668256,
            "range": "± 0.091343",
            "unit": "s",
            "extra": "runs=5/5 wall=1.670371s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.271087,
            "range": "± 0.117873",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.427315,
            "range": "± 0.85959",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.372466,
            "range": "± 0.165105",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.866321,
            "range": "± 0.079507",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.220733,
            "range": "± 0.982153",
            "unit": "s",
            "extra": "runs=5/5 wall=9.222991s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e55239a4c913cc988c5b4b5a3e595d0daa9a58dc",
          "message": "Merge pull request #474 from blooop/wayfinder/devlaunch-471\n\nAsk the clone what it holds, not the branch it is on",
          "timestamp": "2026-08-25T18:16:05+01:00",
          "tree_id": "6514e9c38a6c8f6cdd9420105980784d98ae4ff5",
          "url": "https://github.com/blooop/devlaunch/commit/e55239a4c913cc988c5b4b5a3e595d0daa9a58dc"
        },
        "date": 1787678341196,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.993896,
            "range": "± 0.071263",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.254097,
            "range": "± 0.027421",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000028,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.240127,
            "range": "± 0.064659",
            "unit": "s",
            "extra": "runs=5/5 wall=1.241963s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.972825,
            "range": "± 0.055085",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.067962,
            "range": "± 0.242116",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.654108,
            "range": "± 0.325682",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.094927,
            "range": "± 0.070565",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.589473,
            "range": "± 0.445963",
            "unit": "s",
            "extra": "runs=5/5 wall=7.591413s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "35a9fe69deb7a34edbe71d2ad92016ddd6c2448b",
          "message": "Merge pull request #473 from blooop/docs/additive-address-pools\n\nKeep the stock 172.17 pool in front of the widened one",
          "timestamp": "2026-08-25T18:21:33+01:00",
          "tree_id": "043052899ca158bc0cad05dca1d46d8d21381d72",
          "url": "https://github.com/blooop/devlaunch/commit/35a9fe69deb7a34edbe71d2ad92016ddd6c2448b"
        },
        "date": 1787678658119,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.147491,
            "range": "± 0.036478",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.30105,
            "range": "± 0.019086",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.00001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.458667,
            "range": "± 0.044533",
            "unit": "s",
            "extra": "runs=5/5 wall=1.461411s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.164947,
            "range": "± 0.052011",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.114945,
            "range": "± 0.490141",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.585256,
            "range": "± 0.057516",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.572555,
            "range": "± 0.163338",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.552238,
            "range": "± 0.460094",
            "unit": "s",
            "extra": "runs=5/5 wall=8.554359s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a5c00491d2528599fabe5afbc9431493e0d53b8f",
          "message": "Merge pull request #476 from blooop/wayfinder/devlaunch-464\n\nFetch tags with a forced refspec",
          "timestamp": "2026-08-25T18:45:16+01:00",
          "tree_id": "8fa04245199bd9098260c00218ecf9105e8928be",
          "url": "https://github.com/blooop/devlaunch/commit/a5c00491d2528599fabe5afbc9431493e0d53b8f"
        },
        "date": 1787680081399,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.10994,
            "range": "± 0.101583",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.265844,
            "range": "± 0.0161",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.372272,
            "range": "± 0.112439",
            "unit": "s",
            "extra": "runs=5/5 wall=1.374368s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.128508,
            "range": "± 0.127644",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.105305,
            "range": "± 0.574104",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.177374,
            "range": "± 0.003832",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.564338,
            "range": "± 1.102939",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.098474,
            "range": "± 1.26124",
            "unit": "s",
            "extra": "runs=5/5 wall=8.100923s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bce26d1a8f159e2ebed57b018807aafa2def660e",
          "message": "Merge pull request #479 from blooop/tab_titel\n\nTab reads devlaunch@main; the picker never gives up a branch",
          "timestamp": "2026-08-25T19:16:49+01:00",
          "tree_id": "ffa6da57e5695031fa8359948f7394a7a897f886",
          "url": "https://github.com/blooop/devlaunch/commit/bce26d1a8f159e2ebed57b018807aafa2def660e"
        },
        "date": 1787681985301,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.165409,
            "range": "± 0.115481",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.257341,
            "range": "± 0.112974",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.53136,
            "range": "± 0.136231",
            "unit": "s",
            "extra": "runs=5/5 wall=1.533123s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.266569,
            "range": "± 0.188246",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.873535,
            "range": "± 0.186763",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.912216,
            "range": "± 0.405782",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.210945,
            "range": "± 0.170694",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.444525,
            "range": "± 0.396453",
            "unit": "s",
            "extra": "runs=5/5 wall=8.446385s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5cb909acb2b6fceafc0d3f4507a858270147430d",
          "message": "Merge pull request #478 from blooop/wayfinder/devlaunch-470\n\nPack the bare caches' refs on the sweep",
          "timestamp": "2026-08-25T19:25:57+01:00",
          "tree_id": "1904bc6f5614e7764c261e790fb79497a77431e9",
          "url": "https://github.com/blooop/devlaunch/commit/5cb909acb2b6fceafc0d3f4507a858270147430d"
        },
        "date": 1787682542905,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.376066,
            "range": "± 0.05707",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.348757,
            "range": "± 0.006197",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.722057,
            "range": "± 0.061629",
            "unit": "s",
            "extra": "runs=5/5 wall=1.724286s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.311694,
            "range": "± 0.066947",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.249094,
            "range": "± 0.514804",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.363999,
            "range": "± 0.363589",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.810517,
            "range": "± 0.097833",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.946201,
            "range": "± 0.745663",
            "unit": "s",
            "extra": "runs=5/5 wall=9.948418s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "16605f8b1a1de945e440d6b85d26176d5785c482",
          "message": "Merge pull request #481 from blooop/wayfinder/devlaunch-467\n\nRetire repos_dir",
          "timestamp": "2026-08-25T20:09:40+01:00",
          "tree_id": "9cb9acf413ac2b48d3547e26c071b37b62be8935",
          "url": "https://github.com/blooop/devlaunch/commit/16605f8b1a1de945e440d6b85d26176d5785c482"
        },
        "date": 1787685155028,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.423195,
            "range": "± 0.099911",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.347152,
            "range": "± 0.016493",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.755114,
            "range": "± 0.094219",
            "unit": "s",
            "extra": "runs=5/5 wall=1.757179s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.279961,
            "range": "± 0.046974",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.129529,
            "range": "± 0.556004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.252914,
            "range": "± 0.043072",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.984664,
            "range": "± 0.139287",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.685203,
            "range": "± 0.657373",
            "unit": "s",
            "extra": "runs=5/5 wall=8.687767s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d180c3f3f63b7de9649792bddfd9f901a18b0c4a",
          "message": "Merge pull request #482 from blooop/ags/completion-specs-first\n\nComplete owners before workspace ids",
          "timestamp": "2026-08-25T20:55:56+01:00",
          "tree_id": "16cb1afb01b43362bac7f627c641561d1e4b36b3",
          "url": "https://github.com/blooop/devlaunch/commit/d180c3f3f63b7de9649792bddfd9f901a18b0c4a"
        },
        "date": 1787687949149,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.311039,
            "range": "± 0.136025",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.338803,
            "range": "± 0.010849",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000013",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.66647,
            "range": "± 0.144113",
            "unit": "s",
            "extra": "runs=5/5 wall=1.668826s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.301082,
            "range": "± 0.096131",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.19199,
            "range": "± 0.848039",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.346707,
            "range": "± 0.029677",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.887648,
            "range": "± 0.084959",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.818659,
            "range": "± 0.889857",
            "unit": "s",
            "extra": "runs=5/5 wall=9.820831s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d44971058b951b35bd7ecf27f5fa914ec2a28dc9",
          "message": "Merge pull request #483 from blooop/fixed_width\n\nThe selector is a table, headings and all",
          "timestamp": "2026-08-25T22:41:47+01:00",
          "tree_id": "cabbafa8d5caf14fbb55e3606a8f9447762b2afa",
          "url": "https://github.com/blooop/devlaunch/commit/d44971058b951b35bd7ecf27f5fa914ec2a28dc9"
        },
        "date": 1787694305270,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.659564,
            "range": "± 0.138666",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.486616,
            "range": "± 0.108839",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 2.04941,
            "range": "± 0.21293",
            "unit": "s",
            "extra": "runs=5/5 wall=2.051709s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.278199,
            "range": "± 0.406754",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.455773,
            "range": "± 0.487484",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.347209,
            "range": "± 0.008771",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.822916,
            "range": "± 0.216092",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.427762,
            "range": "± 0.389133",
            "unit": "s",
            "extra": "runs=5/5 wall=9.430148s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cdd31a2620e52ce3696a1d8787d9b2d4495f8677",
          "message": "Merge pull request #486 from blooop/fix/unpushed-guard-counts-tags\n\nThe delete guard stops counting tags the remote carries",
          "timestamp": "2026-08-26T12:13:34+01:00",
          "tree_id": "cc0087dfb92c1a2290e156d491755d9977d4c144",
          "url": "https://github.com/blooop/devlaunch/commit/cdd31a2620e52ce3696a1d8787d9b2d4495f8677"
        },
        "date": 1787742991361,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.446336,
            "range": "± 0.126049",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.424953,
            "range": "± 0.112761",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000046,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.896379,
            "range": "± 0.15391",
            "unit": "s",
            "extra": "runs=5/5 wall=1.898526s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.326906,
            "range": "± 0.158503",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.318937,
            "range": "± 0.377922",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.385518,
            "range": "± 0.016525",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.961596,
            "range": "± 0.095657",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.090671,
            "range": "± 0.42574",
            "unit": "s",
            "extra": "runs=5/5 wall=9.092896s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "018ab950bdafdfa5b405a6e5b0c8ad9c4c3caa9d",
          "message": "Merge pull request #489 from blooop/wayfinder/devlaunch-484\n\ndl <ws> kill: the verb for a workspace that will not answer",
          "timestamp": "2026-08-26T12:59:04+01:00",
          "tree_id": "1dcd5eaa5c6e70aa2eebdf93d15578e81f12b48a",
          "url": "https://github.com/blooop/devlaunch/commit/018ab950bdafdfa5b405a6e5b0c8ad9c4c3caa9d"
        },
        "date": 1787745731391,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.25515,
            "range": "± 0.173389",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.310034,
            "range": "± 0.03406",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000039,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.60838,
            "range": "± 0.172023",
            "unit": "s",
            "extra": "runs=5/5 wall=1.61015s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.14735,
            "range": "± 0.117139",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.51143,
            "range": "± 0.405045",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.360375,
            "range": "± 0.024173",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.599767,
            "range": "± 0.056267",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.768861,
            "range": "± 0.434574",
            "unit": "s",
            "extra": "runs=5/5 wall=8.770856s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2f98b3f8df510197ade3b71f64f153789b3db9c7",
          "message": "Merge pull request #490 from blooop/release/0.20.0\n\nCut 0.20.0",
          "timestamp": "2026-08-26T13:05:20+01:00",
          "tree_id": "6065793bc0239dce0ece13c375e97c31af5add0a",
          "url": "https://github.com/blooop/devlaunch/commit/2f98b3f8df510197ade3b71f64f153789b3db9c7"
        },
        "date": 1787746102667,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.332097,
            "range": "± 0.05663",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.342818,
            "range": "± 0.007381",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.687977,
            "range": "± 0.058159",
            "unit": "s",
            "extra": "runs=5/5 wall=1.690254s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.286722,
            "range": "± 0.091043",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.212821,
            "range": "± 0.4165",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.402036,
            "range": "± 0.442793",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.816811,
            "range": "± 0.10489",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.938495,
            "range": "± 0.580016",
            "unit": "s",
            "extra": "runs=5/5 wall=8.940714s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "34c3f42a8180c8d03f6c6a3120efd099195301e7",
          "message": "Merge pull request #493 from blooop/remote_control\n\naid --remote-control: the session you can pick up on a phone",
          "timestamp": "2026-08-28T19:47:06+01:00",
          "tree_id": "e2218afc4116e44581465f4765ff391812ef3994",
          "url": "https://github.com/blooop/devlaunch/commit/34c3f42a8180c8d03f6c6a3120efd099195301e7"
        },
        "date": 1787943003516,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.218062,
            "range": "± 0.14285",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.325081,
            "range": "± 0.026504",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000021",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.569553,
            "range": "± 0.157276",
            "unit": "s",
            "extra": "runs=5/5 wall=1.571716s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.235262,
            "range": "± 0.201829",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.289002,
            "range": "± 0.404051",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.347003,
            "range": "± 0.004423",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.934858,
            "range": "± 0.287386",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.158829,
            "range": "± 0.580197",
            "unit": "s",
            "extra": "runs=5/5 wall=9.160926s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bbbadbdae6b6ce517070dc008dc5dd326e0a5b0e",
          "message": "Merge pull request #494 from blooop/release/0.21.0\n\nCut 0.21.0",
          "timestamp": "2026-08-28T19:51:23+01:00",
          "tree_id": "da4ef726fa6f9b5d1acd9e19e5adb7b5bddada1b",
          "url": "https://github.com/blooop/devlaunch/commit/bbbadbdae6b6ce517070dc008dc5dd326e0a5b0e"
        },
        "date": 1787943253410,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.157915,
            "range": "± 0.175233",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.269965,
            "range": "± 0.09324",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000056,
            "range": "± 0.000011",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.429035,
            "range": "± 0.195352",
            "unit": "s",
            "extra": "runs=5/5 wall=1.431165s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.113343,
            "range": "± 0.199397",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.971324,
            "range": "± 0.082502",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.273359,
            "range": "± 0.007496",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.625979,
            "range": "± 0.14671",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.074684,
            "range": "± 0.312766",
            "unit": "s",
            "extra": "runs=5/5 wall=8.076903s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7a8d00f976d59fa6ec057982fdfe0ce2a7b277f0",
          "message": "Merge pull request #403 from blooop/docs/launch-timing-numbers-provenance\n\nThese launch seconds measured a build that no longer ships",
          "timestamp": "2026-08-28T19:52:00+01:00",
          "tree_id": "868cdf146e30f4a8e6fc03f13887dfc15d7bc31e",
          "url": "https://github.com/blooop/devlaunch/commit/7a8d00f976d59fa6ec057982fdfe0ce2a7b277f0"
        },
        "date": 1787943464485,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.281103,
            "range": "± 0.077629",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.324519,
            "range": "± 0.023443",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.58065,
            "range": "± 0.084544",
            "unit": "s",
            "extra": "runs=5/5 wall=1.582201s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.27549,
            "range": "± 0.061961",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.615511,
            "range": "± 0.739802",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.404919,
            "range": "± 0.491468",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.461006,
            "range": "± 0.256003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.371839,
            "range": "± 0.760057",
            "unit": "s",
            "extra": "runs=5/5 wall=10.373808s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3dc322d3ed8daa259df5b95dcb7b603d8237f910",
          "message": "Merge pull request #492 from blooop/rme\n\nrme: the delete, and then the shell",
          "timestamp": "2026-08-28T19:59:33+01:00",
          "tree_id": "f042346f3c2d0bca7571afbe98ccc9060b5d17bd",
          "url": "https://github.com/blooop/devlaunch/commit/3dc322d3ed8daa259df5b95dcb7b603d8237f910"
        },
        "date": 1787943728529,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.961284,
            "range": "± 0.062101",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.25634,
            "range": "± 0.023684",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000038,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.232598,
            "range": "± 0.048141",
            "unit": "s",
            "extra": "runs=5/5 wall=1.234417s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.017649,
            "range": "± 0.069361",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.99925,
            "range": "± 0.091795",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.175231,
            "range": "± 0.044418",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.985857,
            "range": "± 0.076497",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.254155,
            "range": "± 0.166414",
            "unit": "s",
            "extra": "runs=5/5 wall=7.256098s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4e43791a8607552582c2e569a69b5f74d931a33b",
          "message": "Merge pull request #491 from blooop/claude-identity-in-workspaces\n\nForward the host's Claude login into workspaces that have none",
          "timestamp": "2026-08-28T20:14:51+01:00",
          "tree_id": "d736930e5ad993735d0d1af59099cfdb6e6de3a1",
          "url": "https://github.com/blooop/devlaunch/commit/4e43791a8607552582c2e569a69b5f74d931a33b"
        },
        "date": 1787944659128,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.035463,
            "range": "± 0.078371",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.236236,
            "range": "± 0.033386",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000025,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.282355,
            "range": "± 0.08559",
            "unit": "s",
            "extra": "runs=5/5 wall=1.284078s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.94575,
            "range": "± 0.061537",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.642778,
            "range": "± 0.553186",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.267458,
            "range": "± 0.007868",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.871986,
            "range": "± 0.140004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.545909,
            "range": "± 0.528933",
            "unit": "s",
            "extra": "runs=5/5 wall=7.547747s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "21b5f35ca05bf444602c47744a97618d09cb86e7",
          "message": "Merge pull request #496 from blooop/remote-control-default\n\nRemote Control on by default, and the two switches that turn it off",
          "timestamp": "2026-08-28T21:06:14+01:00",
          "tree_id": "df3112c5249ed123dc40b7ea3a85b1e2ccf57514",
          "url": "https://github.com/blooop/devlaunch/commit/21b5f35ca05bf444602c47744a97618d09cb86e7"
        },
        "date": 1787947735786,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.176864,
            "range": "± 0.117442",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.251524,
            "range": "± 0.013673",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.406024,
            "range": "± 0.114376",
            "unit": "s",
            "extra": "runs=5/5 wall=1.408118s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.053339,
            "range": "± 0.082088",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.064624,
            "range": "± 0.520489",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.249943,
            "range": "± 0.013511",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.367293,
            "range": "± 0.110031",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.693497,
            "range": "± 0.628813",
            "unit": "s",
            "extra": "runs=5/5 wall=7.695663s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "91eb6d17c20f3f405a26456ded49ba5aa853fb3c",
          "message": "Merge pull request #497 from blooop/release/0.23.0\n\nCut 0.23.0",
          "timestamp": "2026-08-28T21:10:24+01:00",
          "tree_id": "a85bcae8d624a33f4c8359d4914de6921f04ed2a",
          "url": "https://github.com/blooop/devlaunch/commit/91eb6d17c20f3f405a26456ded49ba5aa853fb3c"
        },
        "date": 1787948006117,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.418682,
            "range": "± 0.113148",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.365435,
            "range": "± 0.024418",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000057,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.818853,
            "range": "± 0.114181",
            "unit": "s",
            "extra": "runs=5/5 wall=1.821026s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.422286,
            "range": "± 0.032685",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.559949,
            "range": "± 0.455004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.250648,
            "range": "± 0.047643",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.137318,
            "range": "± 0.147073",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.611428,
            "range": "± 0.4326",
            "unit": "s",
            "extra": "runs=5/5 wall=9.613825s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b2fad91cd51cc5208a222aff33d414d480c84ac6",
          "message": "Merge pull request #498 from blooop/kill_4real\n\nkill deletes the workspace it just unwedged",
          "timestamp": "2026-08-28T21:35:54+01:00",
          "tree_id": "9f019df695d55e944e8d6f77597094433906bb16",
          "url": "https://github.com/blooop/devlaunch/commit/b2fad91cd51cc5208a222aff33d414d480c84ac6"
        },
        "date": 1787949515773,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.323957,
            "range": "± 0.144093",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.280471,
            "range": "± 0.008057",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.602972,
            "range": "± 0.146274",
            "unit": "s",
            "extra": "runs=5/5 wall=1.605159s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.178372,
            "range": "± 0.126222",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.09242,
            "range": "± 0.14565",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.172984,
            "range": "± 0.017751",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.739119,
            "range": "± 0.154273",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.188076,
            "range": "± 0.38984",
            "unit": "s",
            "extra": "runs=5/5 wall=8.190647s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9da6255fb0c5c5d4977f39082348df2f831a4b72",
          "message": "Merge pull request #499 from blooop/release/0.24.0\n\nCut 0.24.0",
          "timestamp": "2026-08-28T21:42:40+01:00",
          "tree_id": "2c305a35efae3c1a8f43d89a764774d30f6e766e",
          "url": "https://github.com/blooop/devlaunch/commit/9da6255fb0c5c5d4977f39082348df2f831a4b72"
        },
        "date": 1787949940056,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.320641,
            "range": "± 0.097404",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.337379,
            "range": "± 0.008826",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000015",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.672022,
            "range": "± 0.093586",
            "unit": "s",
            "extra": "runs=5/5 wall=1.674171s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.314201,
            "range": "± 0.080883",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.04984,
            "range": "± 1.016427",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.337035,
            "range": "± 0.007946",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.870499,
            "range": "± 0.096995",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.612211,
            "range": "± 1.024634",
            "unit": "s",
            "extra": "runs=5/5 wall=9.614353s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "669df0373ac7105d4385e57b9e4183082715d881",
          "message": "Merge pull request #495 from blooop/fix/restore-terminal-after-session\n\nPut the terminal back when a session's child is killed",
          "timestamp": "2026-08-28T22:08:19+01:00",
          "tree_id": "854bb444f6af723cf0a878f38c26a588782b2a49",
          "url": "https://github.com/blooop/devlaunch/commit/669df0373ac7105d4385e57b9e4183082715d881"
        },
        "date": 1787951468619,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.121391,
            "range": "± 0.118149",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.244583,
            "range": "± 0.16837",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.455586,
            "range": "± 0.154497",
            "unit": "s",
            "extra": "runs=5/5 wall=1.457771s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.065173,
            "range": "± 0.047556",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.030957,
            "range": "± 0.443409",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.240289,
            "range": "± 0.013092",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.351594,
            "range": "± 0.282053",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.758243,
            "range": "± 0.428458",
            "unit": "s",
            "extra": "runs=5/5 wall=7.760633s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c89f7d7257cbdf72a9f2d5f698fa785826e69b10",
          "message": "Merge pull request #513 from blooop/docs/431-honest-snapshot-sentence\n\ndocs: fix #431's false snapshot sentence; record the second-copies rule and review ritual in CLAUDE.md",
          "timestamp": "2026-08-29T18:06:34+01:00",
          "tree_id": "9a25f5864c0b7f40f2b48a1fd89acce5e23d580a",
          "url": "https://github.com/blooop/devlaunch/commit/c89f7d7257cbdf72a9f2d5f698fa785826e69b10"
        },
        "date": 1788023374603,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.379481,
            "range": "± 0.070616",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.359372,
            "range": "± 0.011017",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.738504,
            "range": "± 0.065853",
            "unit": "s",
            "extra": "runs=5/5 wall=1.740753s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.361953,
            "range": "± 0.133037",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.251702,
            "range": "± 0.054333",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.333884,
            "range": "± 0.008663",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.031904,
            "range": "± 0.062765",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.004258,
            "range": "± 0.105152",
            "unit": "s",
            "extra": "runs=5/5 wall=9.006798s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e8cc92c7504ce58dad8b4d49e3a566d66077aa8b",
          "message": "Merge pull request #512 from blooop/wayfinder/devlaunch-477\n\nfix: a bare's HEAD symref outlived the branch it named",
          "timestamp": "2026-08-29T18:41:32+01:00",
          "tree_id": "ced800eb5413da2b6e84d751c375161eb3fc2986",
          "url": "https://github.com/blooop/devlaunch/commit/e8cc92c7504ce58dad8b4d49e3a566d66077aa8b"
        },
        "date": 1788025475928,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.358304,
            "range": "± 0.062879",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.353136,
            "range": "± 0.016147",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.715152,
            "range": "± 0.064246",
            "unit": "s",
            "extra": "runs=5/5 wall=1.717229s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.340582,
            "range": "± 0.072352",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.220905,
            "range": "± 0.86481",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.37098,
            "range": "± 0.027457",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.872053,
            "range": "± 0.032361",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.803431,
            "range": "± 0.886078",
            "unit": "s",
            "extra": "runs=5/5 wall=8.805448s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bf64dd6c9815b4c55b5e851023784fef9e19c839",
          "message": "Merge pull request #500 from blooop/release/0.25.0\n\nCut 0.25.0",
          "timestamp": "2026-08-29T20:08:16+01:00",
          "tree_id": "ae5b1c71bb292339749afeb98e63420d998257b5",
          "url": "https://github.com/blooop/devlaunch/commit/bf64dd6c9815b4c55b5e851023784fef9e19c839"
        },
        "date": 1788030681289,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.360638,
            "range": "± 0.153627",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.361489,
            "range": "± 0.093913",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000028,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.754319,
            "range": "± 0.217027",
            "unit": "s",
            "extra": "runs=5/5 wall=1.756038s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.281041,
            "range": "± 0.206204",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.553309,
            "range": "± 0.643515",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.417776,
            "range": "± 0.057187",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.656963,
            "range": "± 0.17842",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.45587,
            "range": "± 0.764266",
            "unit": "s",
            "extra": "runs=5/5 wall=9.457762s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f3e1acb85c1bf5a797e3d7e0ea0460c62a13efec",
          "message": "Merge pull request #516 from blooop/wayfinder/devlaunch-456\n\nKeep devlaunch's own copy of the volume names, and reclaim from it",
          "timestamp": "2026-08-29T20:38:39+01:00",
          "tree_id": "2c73407eae77d1e498ddae725ce940489ce6655c",
          "url": "https://github.com/blooop/devlaunch/commit/f3e1acb85c1bf5a797e3d7e0ea0460c62a13efec"
        },
        "date": 1788032479822,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.192483,
            "range": "± 0.09949",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.29244,
            "range": "± 0.003916",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.483438,
            "range": "± 0.097739",
            "unit": "s",
            "extra": "runs=5/5 wall=1.485317s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.224059,
            "range": "± 0.063252",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.042835,
            "range": "± 0.588122",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.158794,
            "range": "± 0.00567",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.562103,
            "range": "± 0.082916",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.050691,
            "range": "± 0.594906",
            "unit": "s",
            "extra": "runs=5/5 wall=8.052982s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f0da25ca383acbe0a92a0f879e125b85c1e0d64d",
          "message": "Merge pull request #511 from blooop/wayfinder/devlaunch-308\n\nSweep dangling citations to retired Python tests",
          "timestamp": "2026-08-29T20:45:00+01:00",
          "tree_id": "6dd2116c72a42a56d0fabe61c929531da9b00e0e",
          "url": "https://github.com/blooop/devlaunch/commit/f0da25ca383acbe0a92a0f879e125b85c1e0d64d"
        },
        "date": 1788032883510,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.348194,
            "range": "± 0.108774",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.353542,
            "range": "± 0.00453",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000045,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.700162,
            "range": "± 0.106717",
            "unit": "s",
            "extra": "runs=5/5 wall=1.702287s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.377143,
            "range": "± 0.042351",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.213846,
            "range": "± 0.169152",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.331204,
            "range": "± 0.011806",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.941279,
            "range": "± 0.134764",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.86186,
            "range": "± 0.313601",
            "unit": "s",
            "extra": "runs=5/5 wall=8.864228s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "af9f5a8fb2860afd35a63dbc5cc088d8c37c6d8d",
          "message": "Merge pull request #519 from blooop/wayfinder/devlaunch-508\n\nPersist the sweep's notices in the record, and let --ls read them",
          "timestamp": "2026-08-29T20:49:28+01:00",
          "tree_id": "8ec6ef5f0bbde4337f04ebf297c9d0703f8a45fc",
          "url": "https://github.com/blooop/devlaunch/commit/af9f5a8fb2860afd35a63dbc5cc088d8c37c6d8d"
        },
        "date": 1788033135012,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.234286,
            "range": "± 0.060385",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.304043,
            "range": "± 0.012043",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000015",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.539922,
            "range": "± 0.058703",
            "unit": "s",
            "extra": "runs=5/5 wall=1.542097s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.154355,
            "range": "± 0.110477",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.166043,
            "range": "± 0.981427",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.179078,
            "range": "± 0.007534",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.696503,
            "range": "± 0.182455",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.428128,
            "range": "± 1.009855",
            "unit": "s",
            "extra": "runs=5/5 wall=8.43048s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "de26e64ab6d23801383d15d342323305175bd6c2",
          "message": "Merge pull request #515 from blooop/wayfinder/devlaunch-461\n\nName the sources in --purge's leaving list",
          "timestamp": "2026-08-29T20:59:12+01:00",
          "tree_id": "b86354059a68debdb203ce6909ba99e54e3e3261",
          "url": "https://github.com/blooop/devlaunch/commit/de26e64ab6d23801383d15d342323305175bd6c2"
        },
        "date": 1788033728836,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.304701,
            "range": "± 0.114674",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.34678,
            "range": "± 0.006488",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000008",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.652442,
            "range": "± 0.118087",
            "unit": "s",
            "extra": "runs=5/5 wall=1.654553s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.396205,
            "range": "± 0.069428",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.527918,
            "range": "± 0.490345",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.386733,
            "range": "± 0.010025",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.916613,
            "range": "± 0.09562",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.166697,
            "range": "± 0.503869",
            "unit": "s",
            "extra": "runs=5/5 wall=9.168767s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "80acb7646971bf365c361e13d6ce90e4b8dde83d",
          "message": "Merge pull request #505 from blooop/wayfinder/devlaunch-305\n\nCI backstop: cargo test --workspace",
          "timestamp": "2026-08-29T21:03:58+01:00",
          "tree_id": "dace7cc765e367693907a04a1abd41f6fad2390b",
          "url": "https://github.com/blooop/devlaunch/commit/80acb7646971bf365c361e13d6ce90e4b8dde83d"
        },
        "date": 1788034025092,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.458251,
            "range": "± 0.08195",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.36882,
            "range": "± 0.012341",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000008",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.82739,
            "range": "± 0.078354",
            "unit": "s",
            "extra": "runs=5/5 wall=1.829542s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.378352,
            "range": "± 0.045299",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.333936,
            "range": "± 0.080935",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.322209,
            "range": "± 0.011658",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.984025,
            "range": "± 0.084696",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.980494,
            "range": "± 0.181685",
            "unit": "s",
            "extra": "runs=5/5 wall=8.982638s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0950216cf996b8498ac58aa175b323c1e1e3197d",
          "message": "Merge pull request #504 from blooop/wayfinder/devlaunch-349\n\nmetadata.json writes DEL as a raw byte where CPython escapes it",
          "timestamp": "2026-08-29T21:08:56+01:00",
          "tree_id": "dfe97f7fa1a854796f783a5a004be8ef14d30d03",
          "url": "https://github.com/blooop/devlaunch/commit/0950216cf996b8498ac58aa175b323c1e1e3197d"
        },
        "date": 1788034297908,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.026403,
            "range": "± 0.082483",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.269095,
            "range": "± 0.046108",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.321598,
            "range": "± 0.066292",
            "unit": "s",
            "extra": "runs=5/5 wall=1.323554s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.997669,
            "range": "± 0.096456",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.132931,
            "range": "± 0.423294",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.179744,
            "range": "± 0.089851",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.193385,
            "range": "± 0.079123",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.629611,
            "range": "± 0.506084",
            "unit": "s",
            "extra": "runs=5/5 wall=7.631337s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6df02bced6db176f3d4a7504ffc3376acb46c0e4",
          "message": "Merge pull request #506 from blooop/wayfinder/devlaunch-354\n\nThe word grammar's --force rule is unguarded in the same way",
          "timestamp": "2026-08-29T21:17:06+01:00",
          "tree_id": "fd57d30df60acf57664e1e8994083aa75c061311",
          "url": "https://github.com/blooop/devlaunch/commit/6df02bced6db176f3d4a7504ffc3376acb46c0e4"
        },
        "date": 1788034818908,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.363134,
            "range": "± 0.067195",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.349072,
            "range": "± 0.002793",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.715716,
            "range": "± 0.066322",
            "unit": "s",
            "extra": "runs=5/5 wall=1.717751s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.372481,
            "range": "± 0.030717",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.352606,
            "range": "± 0.571518",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.334059,
            "range": "± 0.010526",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.86307,
            "range": "± 0.106894",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.045814,
            "range": "± 0.51205",
            "unit": "s",
            "extra": "runs=5/5 wall=9.048097s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2686879857a263e3164dad1b63a2048b25e18c25",
          "message": "Merge pull request #514 from blooop/wayfinder/devlaunch-340\n\nMove ColdPath and ToolProvisioning into core; complete api's re-exports",
          "timestamp": "2026-08-29T21:21:32+01:00",
          "tree_id": "7bb10aa647f95c24a651bda0e71aa1c1de61f5a0",
          "url": "https://github.com/blooop/devlaunch/commit/2686879857a263e3164dad1b63a2048b25e18c25"
        },
        "date": 1788035052281,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.125932,
            "range": "± 0.110537",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.267452,
            "range": "± 0.074948",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.394325,
            "range": "± 0.071168",
            "unit": "s",
            "extra": "runs=5/5 wall=1.395889s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.98826,
            "range": "± 0.083594",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.099927,
            "range": "± 1.140847",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.256037,
            "range": "± 0.160119",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.087367,
            "range": "± 0.198582",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.426909,
            "range": "± 1.091453",
            "unit": "s",
            "extra": "runs=5/5 wall=7.428655s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ee1eb0b46b319750da16c031174390715f932172",
          "message": "Merge pull request #510 from blooop/wayfinder/devlaunch-357\n\nThe conformance corpus's guards can lose a row silently",
          "timestamp": "2026-08-29T21:26:15+01:00",
          "tree_id": "5c7103707960bb0dd091480cf7d49e8a4916741b",
          "url": "https://github.com/blooop/devlaunch/commit/ee1eb0b46b319750da16c031174390715f932172"
        },
        "date": 1788035358806,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.294141,
            "range": "± 0.047907",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.352963,
            "range": "± 0.007586",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.644885,
            "range": "± 0.049102",
            "unit": "s",
            "extra": "runs=5/5 wall=1.647057s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.359836,
            "range": "± 0.026982",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.460036,
            "range": "± 0.480082",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.338048,
            "range": "± 0.01023",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.890547,
            "range": "± 0.164324",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 10.366898,
            "range": "± 0.453863",
            "unit": "s",
            "extra": "runs=5/5 wall=10.36964s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "64f2621bc8abbbbad37d9c5f070d21e6a9f96b50",
          "message": "Merge pull request #523 from blooop/wayfinder/devlaunch-422\n\nOne reusable OpenSSH connection per workspace",
          "timestamp": "2026-08-29T21:29:04+01:00",
          "tree_id": "6c9a4b10f3fc2d5723110368ac9992e0b38a907f",
          "url": "https://github.com/blooop/devlaunch/commit/64f2621bc8abbbbad37d9c5f070d21e6a9f96b50"
        },
        "date": 1788035523663,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.233312,
            "range": "± 0.101593",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.31036,
            "range": "± 0.015593",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.543211,
            "range": "± 0.096355",
            "unit": "s",
            "extra": "runs=5/5 wall=1.545454s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.244322,
            "range": "± 0.121559",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.946549,
            "range": "± 0.059892",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.17498,
            "range": "± 0.005785",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.788979,
            "range": "± 0.081882",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.158987,
            "range": "± 0.24198",
            "unit": "s",
            "extra": "runs=5/5 wall=8.16135s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "adab656b6d56bccc6ec68e15d34b0fd1586d61c1",
          "message": "Merge pull request #528 from blooop/fix/527-changelog-frozen-sections\n\nRefuse a pull request that files a new entry inside a shipped release",
          "timestamp": "2026-08-29T21:29:33+01:00",
          "tree_id": "cbb091a18c6da8bf770d2bbdc4a221c137cd6209",
          "url": "https://github.com/blooop/devlaunch/commit/adab656b6d56bccc6ec68e15d34b0fd1586d61c1"
        },
        "date": 1788035689056,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.287658,
            "range": "± 0.080601",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.317414,
            "range": "± 0.014489",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.000039",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.608361,
            "range": "± 0.089036",
            "unit": "s",
            "extra": "runs=5/5 wall=1.610589s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.307735,
            "range": "± 0.129776",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.101956,
            "range": "± 0.062308",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.186594,
            "range": "± 0.010794",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.790994,
            "range": "± 0.082306",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.513815,
            "range": "± 0.211997",
            "unit": "s",
            "extra": "runs=5/5 wall=8.516107s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b6da15d5fabc2b5ec58dd34751958a42834eae50",
          "message": "Merge pull request #520 from blooop/wayfinder/devlaunch-410\n\nFold the removal guard into one workspace_remove and swap the api row",
          "timestamp": "2026-08-29T21:45:48+01:00",
          "tree_id": "ba7548b7a2f1af0b9b3cdc9cc62c971a8466ba93",
          "url": "https://github.com/blooop/devlaunch/commit/b6da15d5fabc2b5ec58dd34751958a42834eae50"
        },
        "date": 1788036523841,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.330436,
            "range": "± 0.164178",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.35136,
            "range": "± 0.004864",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000031,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.682003,
            "range": "± 0.160427",
            "unit": "s",
            "extra": "runs=5/5 wall=1.684262s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.32465,
            "range": "± 0.068905",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.27927,
            "range": "± 0.541206",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.352999,
            "range": "± 0.00877",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.079139,
            "range": "± 0.137063",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.957716,
            "range": "± 0.559307",
            "unit": "s",
            "extra": "runs=5/5 wall=8.959748s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3e49af6878396ea36d6d031b2392b6e79d22a683",
          "message": "Merge pull request #524 from blooop/fix/438-id-collision-refusal\n\nRefuse a launch whose derived id collides with a different triple",
          "timestamp": "2026-08-29T21:47:29+01:00",
          "tree_id": "5206cf9823b5324148e8c18af542f99795a40454",
          "url": "https://github.com/blooop/devlaunch/commit/3e49af6878396ea36d6d031b2392b6e79d22a683"
        },
        "date": 1788036695745,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.236492,
            "range": "± 0.029927",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.297915,
            "range": "± 0.015984",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00005,
            "range": "± 0.000013",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.546451,
            "range": "± 0.028718",
            "unit": "s",
            "extra": "runs=5/5 wall=1.548671s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.158073,
            "range": "± 0.152664",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.064318,
            "range": "± 0.549662",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.167771,
            "range": "± 0.007266",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.582645,
            "range": "± 0.179288",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.58011,
            "range": "± 0.50765",
            "unit": "s",
            "extra": "runs=5/5 wall=8.58216s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1404fb443e63bf1aeb24ae06ad2a4ea530fe18cd",
          "message": "Merge pull request #522 from blooop/wayfinder/devlaunch-346\n\nCollapse dl's duplicate indent=2 JSON formatter onto core's",
          "timestamp": "2026-08-29T21:50:44+01:00",
          "tree_id": "9091350de0542ac4739a928b8aa1b298155c592d",
          "url": "https://github.com/blooop/devlaunch/commit/1404fb443e63bf1aeb24ae06ad2a4ea530fe18cd"
        },
        "date": 1788036868803,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.12064,
            "range": "± 0.087195",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.257706,
            "range": "± 0.01479",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.361225,
            "range": "± 0.080334",
            "unit": "s",
            "extra": "runs=5/5 wall=1.362656s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.988348,
            "range": "± 0.036721",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.603352,
            "range": "± 0.334394",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.338818,
            "range": "± 0.101861",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.006779,
            "range": "± 0.108327",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.057192,
            "range": "± 0.307012",
            "unit": "s",
            "extra": "runs=5/5 wall=8.059055s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4eeb2e574d9dca4e84cc41d0990dfc1ae30d6283",
          "message": "Merge pull request #518 from blooop/wayfinder/devlaunch-352\n\nClaim a promised type's canonical rows for the promise file",
          "timestamp": "2026-08-29T22:02:01+01:00",
          "tree_id": "bc0d64fd4f2bf664ad837987019414f4d25205fd",
          "url": "https://github.com/blooop/devlaunch/commit/4eeb2e574d9dca4e84cc41d0990dfc1ae30d6283"
        },
        "date": 1788037493617,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.340613,
            "range": "± 0.085073",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.34774,
            "range": "± 0.013793",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000031,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.688067,
            "range": "± 0.087627",
            "unit": "s",
            "extra": "runs=5/5 wall=1.689861s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.44762,
            "range": "± 0.215134",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.149788,
            "range": "± 0.20352",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.361858,
            "range": "± 0.023637",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.203048,
            "range": "± 0.158964",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.406498,
            "range": "± 0.495968",
            "unit": "s",
            "extra": "runs=5/5 wall=9.408268s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5fa0fd1a7ace5add4d41d39570a75f9145299ac0",
          "message": "Merge pull request #525 from blooop/wayfinder/devlaunch-454\n\nRebuild the agent-worktree sweep on the site subtree",
          "timestamp": "2026-08-29T22:43:15+01:00",
          "tree_id": "0269e523f8b8a3ed2aeb43470e7dc123669d9e4b",
          "url": "https://github.com/blooop/devlaunch/commit/5fa0fd1a7ace5add4d41d39570a75f9145299ac0"
        },
        "date": 1788039957608,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.122988,
            "range": "± 0.116418",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.249062,
            "range": "± 0.011129",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000055,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.373169,
            "range": "± 0.110962",
            "unit": "s",
            "extra": "runs=5/5 wall=1.37527s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.072013,
            "range": "± 0.086167",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.820226,
            "range": "± 0.060269",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.233345,
            "range": "± 0.006803",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.353132,
            "range": "± 0.090457",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.625082,
            "range": "± 0.156763",
            "unit": "s",
            "extra": "runs=5/5 wall=7.62723s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1509f3397d44181ebaca79a2d969058518df0683",
          "message": "Merge pull request #532 from blooop/wayfinder/devlaunch-314\n\nSplit flows/lifecycle.rs along its banners",
          "timestamp": "2026-08-29T23:29:46+01:00",
          "tree_id": "6924d4d2d7aa1cd0261092647a00851203fd5a9b",
          "url": "https://github.com/blooop/devlaunch/commit/1509f3397d44181ebaca79a2d969058518df0683"
        },
        "date": 1788042767283,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.501707,
            "range": "± 0.309024",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.440016,
            "range": "± 0.084098",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.834725,
            "range": "± 0.299937",
            "unit": "s",
            "extra": "runs=5/5 wall=1.836871s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.331148,
            "range": "± 0.07718",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.335736,
            "range": "± 0.429625",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.358743,
            "range": "± 0.006864",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.721926,
            "range": "± 0.153249",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.861349,
            "range": "± 0.414191",
            "unit": "s",
            "extra": "runs=5/5 wall=8.863446s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "741b935160b93eb50cc81470113c1d2b5b991d4c",
          "message": "Merge pull request #534 from blooop/wayfinder/devlaunch-316\n\nDerive a workspace id once, and make the triple the way in",
          "timestamp": "2026-08-30T00:30:51+01:00",
          "tree_id": "9a876ce685e60ee591c50aad72cdd350c5ef9609",
          "url": "https://github.com/blooop/devlaunch/commit/741b935160b93eb50cc81470113c1d2b5b991d4c"
        },
        "date": 1788046411735,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.068646,
            "range": "± 0.147924",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.25825,
            "range": "± 0.017514",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000028,
            "range": "± 0.000015",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.35886,
            "range": "± 0.14437",
            "unit": "s",
            "extra": "runs=5/5 wall=1.360703s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.155496,
            "range": "± 0.048179",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.614981,
            "range": "± 0.122302",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.241233,
            "range": "± 0.017438",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.325149,
            "range": "± 0.103741",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.504582,
            "range": "± 0.192865",
            "unit": "s",
            "extra": "runs=5/5 wall=7.506604s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "21e7b2b979e6bf41c8e0714b565473d42e9d8b52",
          "message": "Merge pull request #539 from blooop/claude/clean-room-arch-review-re7fvf\n\nFix what a clean-room reconstruction of the spec found",
          "timestamp": "2026-09-01T12:07:30+01:00",
          "tree_id": "e26fba2d4aab0ff86203290f794b9f8df597df47",
          "url": "https://github.com/blooop/devlaunch/commit/21e7b2b979e6bf41c8e0714b565473d42e9d8b52"
        },
        "date": 1788261008125,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.994941,
            "range": "± 0.067131",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.271479,
            "range": "± 0.026263",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000022,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.27233,
            "range": "± 0.091062",
            "unit": "s",
            "extra": "runs=5/5 wall=1.273832s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.877916,
            "range": "± 0.021011",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.826369,
            "range": "± 0.175494",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.261407,
            "range": "± 0.026807",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.784383,
            "range": "± 0.1229",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.957012,
            "range": "± 0.237697",
            "unit": "s",
            "extra": "runs=5/5 wall=7.958747s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c2b4ca7619c1f88e0a9f93a46b98e3661f746dc4",
          "message": "Merge pull request #540 from blooop/claude/ls-concurrent-status\n\nAsk the listing's questions together",
          "timestamp": "2026-09-01T13:01:57+01:00",
          "tree_id": "f290636cd44d9e79ece7b98474bf70f255318919",
          "url": "https://github.com/blooop/devlaunch/commit/c2b4ca7619c1f88e0a9f93a46b98e3661f746dc4"
        },
        "date": 1788264285839,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.177927,
            "range": "± 0.0596",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.286997,
            "range": "± 0.935867",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.466818,
            "range": "± 0.893066",
            "unit": "s",
            "extra": "runs=5/5 wall=1.469134s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.149476,
            "range": "± 0.059865",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.037921,
            "range": "± 0.810153",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.172955,
            "range": "± 0.009152",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.609398,
            "range": "± 0.113419",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.877046,
            "range": "± 0.852054",
            "unit": "s",
            "extra": "runs=5/5 wall=8.879375s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "090b9fa5ecd2abe5cddbfe7d918a48d289365c60",
          "message": "Merge pull request #537 from blooop/wayfinder/devlaunch-472\n\nReclaim the tagged derivative subtrees",
          "timestamp": "2026-09-01T13:04:17+01:00",
          "tree_id": "d8c2c07b247cf41fa3986a8eecc7050f54d002da",
          "url": "https://github.com/blooop/devlaunch/commit/090b9fa5ecd2abe5cddbfe7d918a48d289365c60"
        },
        "date": 1788264455710,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.430608,
            "range": "± 0.970242",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.327265,
            "range": "± 0.007498",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00005,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.746444,
            "range": "± 0.971107",
            "unit": "s",
            "extra": "runs=5/5 wall=1.748897s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.234385,
            "range": "± 0.084924",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.110773,
            "range": "± 0.519936",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.192655,
            "range": "± 0.005089",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.701958,
            "range": "± 0.194423",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.227028,
            "range": "± 0.621197",
            "unit": "s",
            "extra": "runs=5/5 wall=8.229513s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "18fc6024f0e20a4f1470ddb4560cc5a1663ffd8c",
          "message": "Merge pull request #541 from blooop/dependabot/github_actions/prefix-dev/setup-pixi-0.10.2\n\nBump prefix-dev/setup-pixi from 0.9.6 to 0.10.2",
          "timestamp": "2026-09-01T13:10:30+01:00",
          "tree_id": "d10e999b23132daf37f3e129a713ffc1e3157cc7",
          "url": "https://github.com/blooop/devlaunch/commit/18fc6024f0e20a4f1470ddb4560cc5a1663ffd8c"
        },
        "date": 1788264812406,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.381468,
            "range": "± 0.112609",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.377415,
            "range": "± 0.116473",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.842366,
            "range": "± 0.188368",
            "unit": "s",
            "extra": "runs=5/5 wall=1.844616s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.393245,
            "range": "± 0.04585",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.272775,
            "range": "± 0.16521",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.349699,
            "range": "± 0.011547",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.063479,
            "range": "± 0.565857",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.342199,
            "range": "± 0.510375",
            "unit": "s",
            "extra": "runs=5/5 wall=9.345352s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c9910a150814408200b283c701a41c1dd250af47",
          "message": "Merge pull request #545 from blooop/fix/timing-total-rounding-flake\n\nStop reading a rounded sixth decimal place as a decomposition bug",
          "timestamp": "2026-09-01T13:15:24+01:00",
          "tree_id": "3242c5c173d0baa172c3ce348279e29932e85e0f",
          "url": "https://github.com/blooop/devlaunch/commit/c9910a150814408200b283c701a41c1dd250af47"
        },
        "date": 1788265087613,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.054508,
            "range": "± 0.082849",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.25916,
            "range": "± 0.100995",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00004,
            "range": "± 0.000009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.293129,
            "range": "± 0.169991",
            "unit": "s",
            "extra": "runs=5/5 wall=1.295003s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.040822,
            "range": "± 0.094048",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.161538,
            "range": "± 0.44485",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.198276,
            "range": "± 0.06995",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.271822,
            "range": "± 0.080952",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.858425,
            "range": "± 0.493663",
            "unit": "s",
            "extra": "runs=5/5 wall=7.860239s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "76e62031e3e29147b8de9670551a824841b5b21e",
          "message": "Merge pull request #542 from blooop/dependabot/github_actions/actions/checkout-7\n\nBump actions/checkout from 4 to 7",
          "timestamp": "2026-09-01T13:16:12+01:00",
          "tree_id": "37119c64dc43b569be53cd8213defb9d124665f0",
          "url": "https://github.com/blooop/devlaunch/commit/76e62031e3e29147b8de9670551a824841b5b21e"
        },
        "date": 1788265255063,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.321577,
            "range": "± 0.135824",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.3173,
            "range": "± 0.018038",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000051,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.6412,
            "range": "± 0.145773",
            "unit": "s",
            "extra": "runs=5/5 wall=1.643606s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.235388,
            "range": "± 0.209108",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.069754,
            "range": "± 0.171166",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.210819,
            "range": "± 0.009853",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.781831,
            "range": "± 0.131579",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.270297,
            "range": "± 0.397053",
            "unit": "s",
            "extra": "runs=5/5 wall=8.272765s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "257e5235d744a5e8c8e3dc59d9da8e237640cbe6",
          "message": "Merge pull request #543 from blooop/dependabot/github_actions/docker/login-action-4\n\nBump docker/login-action from 3 to 4",
          "timestamp": "2026-09-01T13:22:17+01:00",
          "tree_id": "a46a3aedf7e04b200f49609fb43fa7180ef80d81",
          "url": "https://github.com/blooop/devlaunch/commit/257e5235d744a5e8c8e3dc59d9da8e237640cbe6"
        },
        "date": 1788265503529,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.164066,
            "range": "± 0.097533",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.2906,
            "range": "± 0.014056",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.454821,
            "range": "± 0.094933",
            "unit": "s",
            "extra": "runs=5/5 wall=1.456971s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.15486,
            "range": "± 0.082261",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.020374,
            "range": "± 0.799992",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.174743,
            "range": "± 0.008757",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.490445,
            "range": "± 0.091565",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.827258,
            "range": "± 0.779456",
            "unit": "s",
            "extra": "runs=5/5 wall=8.829515s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a946365e7a362f104dbc81c0e5c37e3b5346720d",
          "message": "Merge pull request #544 from blooop/dependabot/github_actions/prefix-dev/rattler-build-action-0.2.39\n\nBump prefix-dev/rattler-build-action from 0.2.38 to 0.2.39",
          "timestamp": "2026-09-01T13:27:52+01:00",
          "tree_id": "8112e30981e839bceaeb61fa8a59618b75b389c7",
          "url": "https://github.com/blooop/devlaunch/commit/a946365e7a362f104dbc81c0e5c37e3b5346720d"
        },
        "date": 1788265849894,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.269347,
            "range": "± 0.834438",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.300888,
            "range": "± 0.014584",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.571154,
            "range": "± 0.836078",
            "unit": "s",
            "extra": "runs=5/5 wall=1.573424s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.36046,
            "range": "± 0.118972",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.136762,
            "range": "± 0.117131",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.205592,
            "range": "± 0.017538",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.998939,
            "range": "± 1.111761",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.676127,
            "range": "± 1.085049",
            "unit": "s",
            "extra": "runs=5/5 wall=8.678838s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "95a594d3cccaa8ddba49109a4306c1a157ced932",
          "message": "Merge pull request #546 from blooop/release/0.26.0\n\nCut 0.26.0",
          "timestamp": "2026-09-01T13:32:49+01:00",
          "tree_id": "8ee6defb035c4938063b03c4845a49bca130844a",
          "url": "https://github.com/blooop/devlaunch/commit/95a594d3cccaa8ddba49109a4306c1a157ced932"
        },
        "date": 1788266136295,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.185173,
            "range": "± 0.05721",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.29182,
            "range": "± 0.019515",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.462932,
            "range": "± 0.052992",
            "unit": "s",
            "extra": "runs=5/5 wall=1.465222s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.185549,
            "range": "± 0.05825",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.146051,
            "range": "± 0.137949",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.172905,
            "range": "± 0.017528",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.723377,
            "range": "± 0.173",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.306321,
            "range": "± 0.287064",
            "unit": "s",
            "extra": "runs=5/5 wall=8.308698s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ffaadb513cefeabdffeff8a1855fda19a5bc2261",
          "message": "Merge pull request #550 from blooop/feat/herdr-agent\n\nfeat(aid): name the agent so a session manager can see it",
          "timestamp": "2026-09-01T22:26:16+01:00",
          "tree_id": "e549abdb644823a46fe033f6b98ad7d5441662e4",
          "url": "https://github.com/blooop/devlaunch/commit/ffaadb513cefeabdffeff8a1855fda19a5bc2261"
        },
        "date": 1788298140247,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.977985,
            "range": "± 0.074069",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.266621,
            "range": "± 0.018585",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000025,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.236031,
            "range": "± 0.08839",
            "unit": "s",
            "extra": "runs=5/5 wall=1.237596s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.999292,
            "range": "± 0.051837",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.86483,
            "range": "± 0.399241",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.262488,
            "range": "± 0.020449",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.931944,
            "range": "± 0.14592",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.204165,
            "range": "± 0.310238",
            "unit": "s",
            "extra": "runs=5/5 wall=7.205906s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1b687adaa9053bd9adb5ef7b7eefe7d6a2420d19",
          "message": "Merge pull request #551 from blooop/release/0.27.0\n\nCut 0.27.0",
          "timestamp": "2026-09-01T22:34:43+01:00",
          "tree_id": "c940a5a4b70b7f0122ccc6b9903216cbc3036383",
          "url": "https://github.com/blooop/devlaunch/commit/1b687adaa9053bd9adb5ef7b7eefe7d6a2420d19"
        },
        "date": 1788298671861,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.3621,
            "range": "± 0.069253",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.367611,
            "range": "± 0.077203",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000014",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.784189,
            "range": "± 0.09931",
            "unit": "s",
            "extra": "runs=5/5 wall=1.786539s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.308133,
            "range": "± 0.234974",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.302041,
            "range": "± 0.602014",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.345686,
            "range": "± 0.027422",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.975154,
            "range": "± 0.207237",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.048297,
            "range": "± 0.78848",
            "unit": "s",
            "extra": "runs=5/5 wall=9.050667s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9a6e6888044fb272cc87f7a40a625f3017a55664",
          "message": "Merge pull request #552 from blooop/feat/herdr-tab-name\n\nfeat: name the herdr tab after the workspace, not just the pane",
          "timestamp": "2026-09-02T20:27:48+01:00",
          "tree_id": "cb4962988ca7c9262183f2ec95a69133cca36ef7",
          "url": "https://github.com/blooop/devlaunch/commit/9a6e6888044fb272cc87f7a40a625f3017a55664"
        },
        "date": 1788377435998,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.191337,
            "range": "± 0.127774",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.274734,
            "range": "± 0.032597",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000051,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.533693,
            "range": "± 0.128518",
            "unit": "s",
            "extra": "runs=5/5 wall=1.535883s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.207733,
            "range": "± 0.153809",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.121,
            "range": "± 0.091563",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.215862,
            "range": "± 0.004027",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.79726,
            "range": "± 0.175486",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.390949,
            "range": "± 0.304533",
            "unit": "s",
            "extra": "runs=5/5 wall=8.393466s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0f7179501242ed98c6e83ca8b6fdf4f937e6d09d",
          "message": "Merge pull request #553 from blooop/release/0.28.0\n\nCut 0.28.0",
          "timestamp": "2026-09-02T20:28:53+01:00",
          "tree_id": "de05bdcbc400cc13309e56e7be96ff3749cb13ef",
          "url": "https://github.com/blooop/devlaunch/commit/0f7179501242ed98c6e83ca8b6fdf4f937e6d09d"
        },
        "date": 1788377638247,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.209131,
            "range": "± 0.203792",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.335774,
            "range": "± 0.095729",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000008",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.547988,
            "range": "± 0.292257",
            "unit": "s",
            "extra": "runs=5/5 wall=1.549661s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.513792,
            "range": "± 0.239994",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.182972,
            "range": "± 0.655413",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.400494,
            "range": "± 0.01342",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.555397,
            "range": "± 0.060401",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.450505,
            "range": "± 0.513397",
            "unit": "s",
            "extra": "runs=5/5 wall=9.452283s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1157b8fe81756c7fa32dedddd06bd4e59bf6f181",
          "message": "Merge pull request #554 from blooop/fix/claude-onboarding-in-workspaces\n\nfix: claude opened its first-run wizard in front of a working token",
          "timestamp": "2026-09-02T21:52:01+01:00",
          "tree_id": "c9858525ff500fc32e1c56ce204b9628c651b090",
          "url": "https://github.com/blooop/devlaunch/commit/1157b8fe81756c7fa32dedddd06bd4e59bf6f181"
        },
        "date": 1788382486069,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.191283,
            "range": "± 0.049143",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.282436,
            "range": "± 0.011808",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000055,
            "range": "± 0.000009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.485164,
            "range": "± 0.055219",
            "unit": "s",
            "extra": "runs=5/5 wall=1.487397s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.208878,
            "range": "± 0.039658",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.068882,
            "range": "± 0.078951",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.202219,
            "range": "± 0.009544",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.707275,
            "range": "± 0.142585",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.096354,
            "range": "± 0.198864",
            "unit": "s",
            "extra": "runs=5/5 wall=8.098826s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8dfb6cfc536853703accd019c1320f624e212955",
          "message": "Merge pull request #555 from blooop/fix/aid-names-the-tab-before-the-editor\n\nfix: aid left the herdr tab unnamed for as long as the prompt took to type",
          "timestamp": "2026-09-02T21:58:49+01:00",
          "tree_id": "8e4fdd7d3bf73228b91948cdfa4ce5c1bd6ab13a",
          "url": "https://github.com/blooop/devlaunch/commit/8dfb6cfc536853703accd019c1320f624e212955"
        },
        "date": 1788382917688,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.959573,
            "range": "± 0.023783",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.257079,
            "range": "± 0.026412",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.21329,
            "range": "± 0.039902",
            "unit": "s",
            "extra": "runs=5/5 wall=1.215062s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.957802,
            "range": "± 0.036326",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.978993,
            "range": "± 0.350697",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.375005,
            "range": "± 0.100884",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.040425,
            "range": "± 0.181867",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.406123,
            "range": "± 0.443395",
            "unit": "s",
            "extra": "runs=5/5 wall=8.410346s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f2392e0d718ef914fd829d5206d543eb2ac9cdf4",
          "message": "Merge pull request #556 from blooop/feat/herdr-visibility\n\nfeat(dl): let an agent inside a workspace report to the manager outside it",
          "timestamp": "2026-09-02T22:34:16+01:00",
          "tree_id": "23a03b484cdcc17f1cb831d27f9607848c0f8ae9",
          "url": "https://github.com/blooop/devlaunch/commit/f2392e0d718ef914fd829d5206d543eb2ac9cdf4"
        },
        "date": 1788385035459,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.324748,
            "range": "± 0.090728",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.329893,
            "range": "± 0.0044",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.659424,
            "range": "± 0.093169",
            "unit": "s",
            "extra": "runs=5/5 wall=1.661452s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.321361,
            "range": "± 0.04054",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.21356,
            "range": "± 1.128734",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.326641,
            "range": "± 0.015723",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.847666,
            "range": "± 0.152306",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.618076,
            "range": "± 1.26615",
            "unit": "s",
            "extra": "runs=5/5 wall=8.620477s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "267243bb182021de21d60a4f777f0f741d6c2408",
          "message": "Merge pull request #557 from blooop/feat/herdr-pane-shell\n\nfeat(dl): a new herdr pane opens a shell in the workspace its tab already holds",
          "timestamp": "2026-09-02T22:34:30+01:00",
          "tree_id": "584d32d5fba1807ed5f9ac8c7c11c6ee08fb175e",
          "url": "https://github.com/blooop/devlaunch/commit/267243bb182021de21d60a4f777f0f741d6c2408"
        },
        "date": 1788385221700,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.373979,
            "range": "± 0.089358",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.342376,
            "range": "± 0.004686",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000031,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.715563,
            "range": "± 0.091488",
            "unit": "s",
            "extra": "runs=5/5 wall=1.717651s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.492612,
            "range": "± 0.16487",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.454743,
            "range": "± 0.219056",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.371193,
            "range": "± 0.006642",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.273181,
            "range": "± 0.235853",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.711429,
            "range": "± 0.397261",
            "unit": "s",
            "extra": "runs=5/5 wall=9.713677s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5b7d12f935c5222cec479ac591d987794182d808",
          "message": "Merge pull request #558 from blooop/release/0.29.0\n\nCut 0.29.0",
          "timestamp": "2026-09-02T22:47:16+01:00",
          "tree_id": "eef1ae1f09825253f46437d91db9d73bef4c306d",
          "url": "https://github.com/blooop/devlaunch/commit/5b7d12f935c5222cec479ac591d987794182d808"
        },
        "date": 1788385818213,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.338244,
            "range": "± 0.133607",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.340706,
            "range": "± 0.018379",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.716408,
            "range": "± 0.13304",
            "unit": "s",
            "extra": "runs=5/5 wall=1.718765s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.262632,
            "range": "± 0.105484",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.205378,
            "range": "± 0.465775",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.336349,
            "range": "± 0.005549",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.816143,
            "range": "± 0.13675",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.725678,
            "range": "± 0.532218",
            "unit": "s",
            "extra": "runs=5/5 wall=8.728s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d51b0a50704c2880a9f5acb207f5026f9987c404",
          "message": "Merge pull request #569 from blooop/fix/probe-test-constant\n\nfix: a probe test asserted a constant only a GitHub runner makes true",
          "timestamp": "2026-09-04T12:47:20+01:00",
          "tree_id": "5a2b599fef1d80e3062625c8e9eeba98a53d7e6a",
          "url": "https://github.com/blooop/devlaunch/commit/d51b0a50704c2880a9f5acb207f5026f9987c404"
        },
        "date": 1788522621635,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.024283,
            "range": "± 0.09327",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.233489,
            "range": "± 0.086061",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.262055,
            "range": "± 0.111797",
            "unit": "s",
            "extra": "runs=5/5 wall=1.263602s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.869802,
            "range": "± 0.049045",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.388801,
            "range": "± 0.377666",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.336783,
            "range": "± 0.054991",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.149313,
            "range": "± 0.332933",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.513596,
            "range": "± 0.336239",
            "unit": "s",
            "extra": "runs=5/5 wall=7.515262s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Joshua Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1ca10195d3af00ad6821179cddd4c8156fc09de4",
          "message": "Merge pull request #570 from blooop/fix/claude-config-dir\n\nfix: the host ignored $CLAUDE_CONFIG_DIR and read ~/.claude regardless",
          "timestamp": "2026-09-04T12:48:00+01:00",
          "tree_id": "469416d9be4f99e65a387d31e6984000d3d4bfee",
          "url": "https://github.com/blooop/devlaunch/commit/1ca10195d3af00ad6821179cddd4c8156fc09de4"
        },
        "date": 1788522824302,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.275262,
            "range": "± 0.065534",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.340718,
            "range": "± 0.026607",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000032,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.632346,
            "range": "± 0.065209",
            "unit": "s",
            "extra": "runs=5/5 wall=1.634186s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.249457,
            "range": "± 0.077199",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.600774,
            "range": "± 0.55264",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.36196,
            "range": "± 0.016356",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.763879,
            "range": "± 0.119813",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.870324,
            "range": "± 0.595179",
            "unit": "s",
            "extra": "runs=5/5 wall=9.872334s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Joshua Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c3aedead0f8fc219b7051fe6f7d832d67ae07e6b",
          "message": "Merge pull request #571 from blooop/feat/claude-profile\n\nfeat: --claude-profile forwards a named Claude login",
          "timestamp": "2026-09-04T12:52:42+01:00",
          "tree_id": "f1cc94e65658fa16fc0903d87acdfcfea6d1877c",
          "url": "https://github.com/blooop/devlaunch/commit/c3aedead0f8fc219b7051fe6f7d832d67ae07e6b"
        },
        "date": 1788522995158,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.099148,
            "range": "± 0.051515",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.264662,
            "range": "± 0.014731",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.364755,
            "range": "± 0.038105",
            "unit": "s",
            "extra": "runs=5/5 wall=1.366825s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.051092,
            "range": "± 0.069933",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.013927,
            "range": "± 0.871808",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.165611,
            "range": "± 0.011815",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.390992,
            "range": "± 0.152813",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.914645,
            "range": "± 0.94124",
            "unit": "s",
            "extra": "runs=5/5 wall=7.91681s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Joshua Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "26e6369ee4bd3c30b57c1746493146aebb500f7c",
          "message": "Merge pull request #572 from blooop/feat/claude-profiles-list\n\nfeat: dl --claude-profiles names the account behind each profile",
          "timestamp": "2026-09-04T12:56:48+01:00",
          "tree_id": "3a352954be3dba5e3fd5e7d1bd9a8a4d50cdc94e",
          "url": "https://github.com/blooop/devlaunch/commit/26e6369ee4bd3c30b57c1746493146aebb500f7c"
        },
        "date": 1788523183390,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.239274,
            "range": "± 0.104228",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.304131,
            "range": "± 0.003803",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000039,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.547402,
            "range": "± 0.106353",
            "unit": "s",
            "extra": "runs=5/5 wall=1.549199s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.371924,
            "range": "± 0.092934",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.377959,
            "range": "± 0.143933",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.374322,
            "range": "± 0.021028",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.414126,
            "range": "± 0.085641",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.431545,
            "range": "± 0.211668",
            "unit": "s",
            "extra": "runs=5/5 wall=8.433384s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Joshua Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "79457e9f7ae6ce5b1439b0ab90699485455be1b7",
          "message": "Merge pull request #573 from blooop/feat/herdr-claude-profile\n\nfeat: a herdr pane says which Claude account its agent is running as",
          "timestamp": "2026-09-04T13:01:40+01:00",
          "tree_id": "da220e12e4def4b4450a9d593fb6b8c8ca7f858a",
          "url": "https://github.com/blooop/devlaunch/commit/79457e9f7ae6ce5b1439b0ab90699485455be1b7"
        },
        "date": 1788523464423,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.995214,
            "range": "± 0.082517",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.228602,
            "range": "± 0.00547",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00004,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.235056,
            "range": "± 0.079669",
            "unit": "s",
            "extra": "runs=5/5 wall=1.236855s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.009606,
            "range": "± 0.09394",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.151434,
            "range": "± 0.348069",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.324328,
            "range": "± 0.068279",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.147765,
            "range": "± 0.080468",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.746064,
            "range": "± 0.251582",
            "unit": "s",
            "extra": "runs=5/5 wall=7.747927s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a009dad7e1c4702e3fa66a7edf523edc05978786",
          "message": "Merge pull request #578 from blooop/release/0.31.0\n\nCut 0.31.0",
          "timestamp": "2026-09-04T13:14:07+01:00",
          "tree_id": "6c64f35f6abd3793c1cd24b1766302e6b0fe3a2f",
          "url": "https://github.com/blooop/devlaunch/commit/a009dad7e1c4702e3fa66a7edf523edc05978786"
        },
        "date": 1788524217530,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.10647,
            "range": "± 0.162528",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.250878,
            "range": "± 0.030901",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00004,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.355516,
            "range": "± 0.158463",
            "unit": "s",
            "extra": "runs=5/5 wall=1.357378s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.009801,
            "range": "± 0.09045",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.261029,
            "range": "± 0.18461",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.189611,
            "range": "± 0.030822",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.049048,
            "range": "± 0.111675",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.434654,
            "range": "± 0.231574",
            "unit": "s",
            "extra": "runs=5/5 wall=7.436471s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "01f71c72f60aa5c777e06a406570a637617e1fe4",
          "message": "Merge pull request #580 from blooop/refactor/claude-profile-columns\n\nrefactor: the profile listing's columns move to where dl's rendering is tested",
          "timestamp": "2026-09-04T13:35:45+01:00",
          "tree_id": "f06c4ada5557c7c4699f1127b29052abdaaeb195",
          "url": "https://github.com/blooop/devlaunch/commit/01f71c72f60aa5c777e06a406570a637617e1fe4"
        },
        "date": 1788525515186,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.15296,
            "range": "± 0.129981",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.281343,
            "range": "± 0.020474",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00005,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.423352,
            "range": "± 0.118129",
            "unit": "s",
            "extra": "runs=5/5 wall=1.425458s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.060695,
            "range": "± 0.085323",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.041836,
            "range": "± 0.034948",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.179523,
            "range": "± 0.007666",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.519003,
            "range": "± 0.098333",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.928173,
            "range": "± 0.136367",
            "unit": "s",
            "extra": "runs=5/5 wall=7.930328s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b5d03001d199290b9dc80f6cac04d7c91f8a1744",
          "message": "Merge pull request #561 from blooop/fix/560-a-warm-launch-says-what-it-skipped\n\nfix: a warm launch says what it skipped (#560 sections 1 and 2)",
          "timestamp": "2026-09-04T12:55:36Z",
          "tree_id": "14fc7532b6d4d29188fd8547b183ff40a6ea4cbc",
          "url": "https://github.com/blooop/devlaunch/commit/b5d03001d199290b9dc80f6cac04d7c91f8a1744"
        },
        "date": 1788526719071,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.332422,
            "range": "± 0.044614",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.337958,
            "range": "± 0.023955",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000013",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.675227,
            "range": "± 0.054096",
            "unit": "s",
            "extra": "runs=5/5 wall=1.677291s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.30118,
            "range": "± 0.223334",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.343701,
            "range": "± 0.059507",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.358899,
            "range": "± 0.006596",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.938524,
            "range": "± 0.195724",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.873445,
            "range": "± 0.398438",
            "unit": "s",
            "extra": "runs=5/5 wall=8.875807s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a9f49025e83afca8298e426c1f9efe4665b286c5",
          "message": "Merge pull request #577 from blooop/fix/575-reclaim-the-launch-locks\n\nfix: a per-workspace launch lock was never reclaimed by anything but --purge",
          "timestamp": "2026-09-04T14:08:43+01:00",
          "tree_id": "ead4cb43e7dfeb17ecb5e7fbdc88576dc0037aa1",
          "url": "https://github.com/blooop/devlaunch/commit/a9f49025e83afca8298e426c1f9efe4665b286c5"
        },
        "date": 1788527504216,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.452132,
            "range": "± 0.145085",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.33778,
            "range": "± 0.003461",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000045,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.798089,
            "range": "± 0.142643",
            "unit": "s",
            "extra": "runs=5/5 wall=1.800332s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.28364,
            "range": "± 0.048852",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.132973,
            "range": "± 0.47061",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.369854,
            "range": "± 0.014316",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.838849,
            "range": "± 0.123179",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.55385,
            "range": "± 0.420721",
            "unit": "s",
            "extra": "runs=5/5 wall=8.556031s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4af27b37c10ae08225016545ffd2dcaeb9bfa4bb",
          "message": "Merge pull request #581 from blooop/release/0.32.0\n\nCut 0.32.0",
          "timestamp": "2026-09-04T14:15:38+01:00",
          "tree_id": "a31ff1bc920879e34f64c380636fdf5cec49499a",
          "url": "https://github.com/blooop/devlaunch/commit/4af27b37c10ae08225016545ffd2dcaeb9bfa4bb"
        },
        "date": 1788527905588,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.303568,
            "range": "± 0.168194",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.242667,
            "range": "± 0.029009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00005,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.604633,
            "range": "± 0.1806",
            "unit": "s",
            "extra": "runs=5/5 wall=1.606742s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.081728,
            "range": "± 0.139385",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.951453,
            "range": "± 0.523888",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.257773,
            "range": "± 0.009188",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.434991,
            "range": "± 0.208246",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.963061,
            "range": "± 0.265394",
            "unit": "s",
            "extra": "runs=5/5 wall=7.965558s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ebb70eb18fd7568e9e5e491fcd989fdefc91d4f9",
          "message": "Merge pull request #585 from blooop/fix/584-full-auto-for-every-agent\n\naid: start every agent in full auto, not just claude",
          "timestamp": "2026-09-07T13:31:25+01:00",
          "tree_id": "43b35df1bcd4317185cec0f94c40c8f8358cbe63",
          "url": "https://github.com/blooop/devlaunch/commit/ebb70eb18fd7568e9e5e491fcd989fdefc91d4f9"
        },
        "date": 1788784450444,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.984706,
            "range": "± 0.073679",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.230667,
            "range": "± 0.007853",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000046,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.210579,
            "range": "± 0.076026",
            "unit": "s",
            "extra": "runs=5/5 wall=1.212711s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.946221,
            "range": "± 0.055218",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.76213,
            "range": "± 0.551502",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.253948,
            "range": "± 0.013562",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.161955,
            "range": "± 0.132259",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.950389,
            "range": "± 0.530664",
            "unit": "s",
            "extra": "runs=5/5 wall=7.952509s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c7a12e6decf96ff89ae222cf7b8477e2086b0e89",
          "message": "Merge pull request #586 from blooop/release/0.33.0\n\nCut 0.33.0",
          "timestamp": "2026-09-07T13:38:37+01:00",
          "tree_id": "b5acf79f5310bfcdc70ddc7a59a141aa263e50f0",
          "url": "https://github.com/blooop/devlaunch/commit/c7a12e6decf96ff89ae222cf7b8477e2086b0e89"
        },
        "date": 1788784899185,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.334152,
            "range": "± 0.089693",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.43103,
            "range": "± 0.075477",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000035,
            "range": "± 0.00001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.76997,
            "range": "± 0.106633",
            "unit": "s",
            "extra": "runs=5/5 wall=1.771981s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.36926,
            "range": "± 0.114581",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.108534,
            "range": "± 0.422518",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.350541,
            "range": "± 0.015139",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.037174,
            "range": "± 0.441887",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.081667,
            "range": "± 0.460971",
            "unit": "s",
            "extra": "runs=5/5 wall=9.084499s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4f765953eef80350fe1269c2e8983eece7a9f5b6",
          "message": "Merge pull request #582 from blooop/fix/ssh-agent-socket-path\n\nfix: bind the ssh agent socket from $SSH_AUTH_SOCK, not a guess at its path",
          "timestamp": "2026-09-09T07:25:44+01:00",
          "tree_id": "be96946d0e46ec2a9a9db738d4a9ea626746d3e7",
          "url": "https://github.com/blooop/devlaunch/commit/4f765953eef80350fe1269c2e8983eece7a9f5b6"
        },
        "date": 1788935309515,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.204929,
            "range": "± 0.171936",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.299612,
            "range": "± 0.009507",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.521748,
            "range": "± 0.169587",
            "unit": "s",
            "extra": "runs=5/5 wall=1.523328s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.091041,
            "range": "± 0.034455",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.297887,
            "range": "± 0.206144",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.367069,
            "range": "± 0.139589",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.063811,
            "range": "± 0.120222",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.789258,
            "range": "± 0.298714",
            "unit": "s",
            "extra": "runs=5/5 wall=7.791004s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4060d5f68a6da8e8c8a15f5acd85ab6c3370241e",
          "message": "Merge pull request #583 from blooop/fix/empty-credentials-stub-defeats-token-forwarding\n\nfix: an empty seeded .credentials.json is a logged-out session that wins",
          "timestamp": "2026-09-09T08:52:41+01:00",
          "tree_id": "cf421f7ee0846fc02b8ed5fa1afc6d73fc2ca704",
          "url": "https://github.com/blooop/devlaunch/commit/4060d5f68a6da8e8c8a15f5acd85ab6c3370241e"
        },
        "date": 1788940545214,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.302153,
            "range": "± 0.046991",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.340539,
            "range": "± 0.014045",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.000009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.641597,
            "range": "± 0.054934",
            "unit": "s",
            "extra": "runs=5/5 wall=1.643929s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.367431,
            "range": "± 0.050947",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.214328,
            "range": "± 0.054691",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.340793,
            "range": "± 0.009088",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.957175,
            "range": "± 0.145343",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.841358,
            "range": "± 0.191163",
            "unit": "s",
            "extra": "runs=5/5 wall=8.843517s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "28dd5637b3a9c257563352d01f4c77659fddb330",
          "message": "Merge pull request #587 from blooop/release/0.34.0\n\nCut 0.34.0",
          "timestamp": "2026-09-09T09:05:57+01:00",
          "tree_id": "deede5649670e77e9377fea701e06c941e042a88",
          "url": "https://github.com/blooop/devlaunch/commit/28dd5637b3a9c257563352d01f4c77659fddb330"
        },
        "date": 1788941338176,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.318748,
            "range": "± 0.054083",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.348915,
            "range": "± 0.017725",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00005,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.712631,
            "range": "± 0.053137",
            "unit": "s",
            "extra": "runs=5/5 wall=1.714739s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.314547,
            "range": "± 0.116528",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.158466,
            "range": "± 0.493049",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.264106,
            "range": "± 0.040889",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.789295,
            "range": "± 0.13361",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.616411,
            "range": "± 0.486455",
            "unit": "s",
            "extra": "runs=5/5 wall=8.618574s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3ee4419a07e59ad670c54f84ecfd91af68799adb",
          "message": "Merge pull request #588 from blooop/feat/shared-agent-skills\n\nfeat: share Claude and Codex skills in the container feature",
          "timestamp": "2026-09-09T11:17:36+01:00",
          "tree_id": "70029081432e39acc79db500aa43260d0e5048fb",
          "url": "https://github.com/blooop/devlaunch/commit/3ee4419a07e59ad670c54f84ecfd91af68799adb"
        },
        "date": 1788949240863,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.102982,
            "range": "± 0.276077",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.228531,
            "range": "± 0.017072",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000031,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.337873,
            "range": "± 0.281492",
            "unit": "s",
            "extra": "runs=5/5 wall=1.339937s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.908474,
            "range": "± 0.059982",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.2098,
            "range": "± 0.15222",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.247188,
            "range": "± 0.050843",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.958591,
            "range": "± 0.13898",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.381299,
            "range": "± 0.263183",
            "unit": "s",
            "extra": "runs=5/5 wall=7.383794s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4db34275350471c96d8dcd5d804bdb209222fccd",
          "message": "Merge pull request #589 from blooop/release/0.35.0\n\nRelease 0.35.0",
          "timestamp": "2026-09-09T11:26:32+01:00",
          "tree_id": "8e6d9c7436c258b31a86546741470caa45e17d3a",
          "url": "https://github.com/blooop/devlaunch/commit/4db34275350471c96d8dcd5d804bdb209222fccd"
        },
        "date": 1788949771629,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.314853,
            "range": "± 0.033331",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.338048,
            "range": "± 0.002327",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.659564,
            "range": "± 0.033357",
            "unit": "s",
            "extra": "runs=5/5 wall=1.661875s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.275356,
            "range": "± 0.072755",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.12338,
            "range": "± 0.924407",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.337647,
            "range": "± 0.005832",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.828535,
            "range": "± 0.065355",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.567379,
            "range": "± 0.925623",
            "unit": "s",
            "extra": "runs=5/5 wall=8.569746s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "908a24ee21a14207e150071d3af65c5366da13c7",
          "message": "Merge pull request #590 from blooop/fix/prebuild-context-hashes-only-what-reaches-the-image\n\nfix: the prebuild tag moved for files the image cannot see",
          "timestamp": "2026-09-09T12:30:20+01:00",
          "tree_id": "acc6c7d89475cf69eda542ba5cc1104b5653a402",
          "url": "https://github.com/blooop/devlaunch/commit/908a24ee21a14207e150071d3af65c5366da13c7"
        },
        "date": 1788953588077,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.332446,
            "range": "± 0.545001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.288715,
            "range": "± 0.057671",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000053,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.694098,
            "range": "± 0.544272",
            "unit": "s",
            "extra": "runs=5/5 wall=1.69632s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.166798,
            "range": "± 0.078519",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.046122,
            "range": "± 0.418748",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.199202,
            "range": "± 0.021853",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.630135,
            "range": "± 0.062982",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.108664,
            "range": "± 0.389622",
            "unit": "s",
            "extra": "runs=5/5 wall=8.111156s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0db5027837e1cf7ae44793431ec185dbf0a4fdd3",
          "message": "Merge pull request #592 from blooop/autocomplete\n\nfix: a flag before the workspace spec stopped tab completion",
          "timestamp": "2026-09-09T14:32:39+01:00",
          "tree_id": "cf5229a7254bb3e60ee35fc39d9b20a277e612d6",
          "url": "https://github.com/blooop/devlaunch/commit/0db5027837e1cf7ae44793431ec185dbf0a4fdd3"
        },
        "date": 1788960941846,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.387323,
            "range": "± 0.086942",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.347247,
            "range": "± 0.009373",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000046,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.743885,
            "range": "± 0.090927",
            "unit": "s",
            "extra": "runs=5/5 wall=1.746218s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.332188,
            "range": "± 0.100132",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.19947,
            "range": "± 0.079692",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.349364,
            "range": "± 0.020915",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.931356,
            "range": "± 0.08436",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.894929,
            "range": "± 0.11273",
            "unit": "s",
            "extra": "runs=5/5 wall=8.897589s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2f05c38f4e36653efa41e415625c502d1a2383c6",
          "message": "Merge pull request #593 from blooop/release/0.36.0\n\nCut 0.36.0",
          "timestamp": "2026-09-09T14:38:57+01:00",
          "tree_id": "43feab072ce7ce84601f09ec88ecbf2ec40f95b4",
          "url": "https://github.com/blooop/devlaunch/commit/2f05c38f4e36653efa41e415625c502d1a2383c6"
        },
        "date": 1788961305676,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.11578,
            "range": "± 0.116515",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.262386,
            "range": "± 0.020001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000045,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.385162,
            "range": "± 0.098485",
            "unit": "s",
            "extra": "runs=5/5 wall=1.387837s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.105335,
            "range": "± 0.050349",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.901467,
            "range": "± 0.378813",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.235722,
            "range": "± 0.016463",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.141674,
            "range": "± 0.049788",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.498421,
            "range": "± 0.400698",
            "unit": "s",
            "extra": "runs=5/5 wall=7.500957s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "84cfaf13792f17c251e183306bd65903919c8bc6",
          "message": "Merge pull request #591 from blooop/fix/dl-run-argv-quoting\n\nfix: dl -- <cmd> re-splits every quoted argument it is given",
          "timestamp": "2026-09-09T16:04:13+01:00",
          "tree_id": "8438f5124605479f8f012c70fb5e0cde263f8b8b",
          "url": "https://github.com/blooop/devlaunch/commit/84cfaf13792f17c251e183306bd65903919c8bc6"
        },
        "date": 1788966437561,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.317608,
            "range": "± 0.103235",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.35506,
            "range": "± 0.011265",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000045,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.681119,
            "range": "± 0.100159",
            "unit": "s",
            "extra": "runs=5/5 wall=1.683103s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.317754,
            "range": "± 0.044902",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.491427,
            "range": "± 0.52408",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.361867,
            "range": "± 0.011715",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.97899,
            "range": "± 0.155562",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.459838,
            "range": "± 0.515045",
            "unit": "s",
            "extra": "runs=5/5 wall=9.462267s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "07eccdd053a5db2d720a433d29d5956406140d0d",
          "message": "Merge pull request #594 from blooop/release/0.37.0\n\nrelease: 0.37.0, and move the argv entry out of the shipped 0.36.0",
          "timestamp": "2026-09-09T16:40:42+01:00",
          "tree_id": "499d488a6ddde5f4c1873e99ffccddee55537cbe",
          "url": "https://github.com/blooop/devlaunch/commit/07eccdd053a5db2d720a433d29d5956406140d0d"
        },
        "date": 1788968620284,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.152435,
            "range": "± 0.051913",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.328119,
            "range": "± 0.015212",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00004,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.486856,
            "range": "± 0.064574",
            "unit": "s",
            "extra": "runs=5/5 wall=1.488386s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.061137,
            "range": "± 0.039432",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.235274,
            "range": "± 0.318308",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.468461,
            "range": "± 0.142032",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.082364,
            "range": "± 0.119155",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.835732,
            "range": "± 0.408364",
            "unit": "s",
            "extra": "runs=5/5 wall=7.837483s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7653de371a4c91647110726584b63868120343cb",
          "message": "Merge pull request #595 from blooop/fix/version-collision-is-loud\n\nfix: a version collision published nothing and said nothing",
          "timestamp": "2026-09-09T17:22:48+01:00",
          "tree_id": "fcab0feaa006413c9f21b7dafe90f1315321ef75",
          "url": "https://github.com/blooop/devlaunch/commit/7653de371a4c91647110726584b63868120343cb"
        },
        "date": 1788971177057,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.231237,
            "range": "± 0.208261",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.32818,
            "range": "± 0.102145",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00003,
            "range": "± 0.00001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.600252,
            "range": "± 0.210069",
            "unit": "s",
            "extra": "runs=5/5 wall=1.602078s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.345938,
            "range": "± 0.087622",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.562044,
            "range": "± 1.103171",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.422295,
            "range": "± 0.046873",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.814546,
            "range": "± 1.279546",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.316746,
            "range": "± 1.465067",
            "unit": "s",
            "extra": "runs=5/5 wall=9.318688s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "999a180c3b90aa9d356831edafa8308f1ff12ff3",
          "message": "Merge pull request #596 from blooop/refactor/remote-command-argv-or-script\n\nrefactor: RemotePayload::wrap could not tell argv from a shell script",
          "timestamp": "2026-09-09T17:35:51+01:00",
          "tree_id": "717c858b6f7caeb7394f6a147f5b2fa2a06e1bc9",
          "url": "https://github.com/blooop/devlaunch/commit/999a180c3b90aa9d356831edafa8308f1ff12ff3"
        },
        "date": 1788971945002,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.936273,
            "range": "± 0.05793",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.25725,
            "range": "± 0.03186",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000029,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.237123,
            "range": "± 0.076215",
            "unit": "s",
            "extra": "runs=5/5 wall=1.238655s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.002663,
            "range": "± 0.159743",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.056841,
            "range": "± 0.9223",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.377473,
            "range": "± 0.078495",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.071691,
            "range": "± 0.259458",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.6519,
            "range": "± 0.8688",
            "unit": "s",
            "extra": "runs=5/5 wall=8.653761s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1c6a2db95e9b47a2bf6091613aca8ada3a2bbcb1",
          "message": "Merge pull request #597 from blooop/release/0.38.0\n\nCut 0.38.0",
          "timestamp": "2026-09-09T19:47:10+01:00",
          "tree_id": "1144c899ff1871e459d68ad9babe718589a6e476",
          "url": "https://github.com/blooop/devlaunch/commit/1c6a2db95e9b47a2bf6091613aca8ada3a2bbcb1"
        },
        "date": 1788979798918,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.204331,
            "range": "± 0.049148",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.288444,
            "range": "± 0.009478",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000045,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.493739,
            "range": "± 0.042237",
            "unit": "s",
            "extra": "runs=5/5 wall=1.496s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.187206,
            "range": "± 0.032041",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.953348,
            "range": "± 0.876776",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.169969,
            "range": "± 0.008959",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.367414,
            "range": "± 0.209404",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.703499,
            "range": "± 1.034297",
            "unit": "s",
            "extra": "runs=5/5 wall=8.706425s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e34d4205b30af234a20fcbfa207d3fbadae88465",
          "message": "Merge pull request #598 from blooop/reliable_break\n\nfix: a launch killed mid setup pass was never provisioned again (0.39.0)",
          "timestamp": "2026-09-09T20:22:34+01:00",
          "tree_id": "9f6e504d1d9d85950806796d980e2b62eda8eab6",
          "url": "https://github.com/blooop/devlaunch/commit/e34d4205b30af234a20fcbfa207d3fbadae88465"
        },
        "date": 1788981921616,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.207495,
            "range": "± 0.020011",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.303208,
            "range": "± 0.058534",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.509988,
            "range": "± 0.046941",
            "unit": "s",
            "extra": "runs=5/5 wall=1.51216s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.227325,
            "range": "± 0.099369",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.099019,
            "range": "± 0.481485",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.200316,
            "range": "± 0.023674",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.616419,
            "range": "± 0.081408",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.202378,
            "range": "± 0.538226",
            "unit": "s",
            "extra": "runs=5/5 wall=8.204718s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "06cb1b65bd572525d34b171e058b1309ad529d86",
          "message": "Merge pull request #599 from blooop/pr_link\n\nfeat: a GitHub pull request link goes where a branch name goes",
          "timestamp": "2026-09-09T22:26:29+01:00",
          "tree_id": "18569cc8797366fba51fc41da2d159f76d6f085a",
          "url": "https://github.com/blooop/devlaunch/commit/06cb1b65bd572525d34b171e058b1309ad529d86"
        },
        "date": 1788989391943,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.32064,
            "range": "± 0.084078",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.341458,
            "range": "± 0.022314",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00003,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.668381,
            "range": "± 0.095981",
            "unit": "s",
            "extra": "runs=5/5 wall=1.670283s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.229812,
            "range": "± 0.219446",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.235378,
            "range": "± 0.811035",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.455788,
            "range": "± 0.069095",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.878475,
            "range": "± 0.108081",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.987042,
            "range": "± 1.06161",
            "unit": "s",
            "extra": "runs=5/5 wall=9.988882s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "debe1b9e7561a0f4a7483bf47cbac63935380ab1",
          "message": "Merge pull request #601 from blooop/fix/600-launch-says-devpod-lock-blocked\n\nfix: a launch blocked on devpod's workspace lock says so while it waits",
          "timestamp": "2026-09-10T09:42:15+01:00",
          "tree_id": "8fdccb412ebd1e48518a9a4ee2d3eb5840fb0c06",
          "url": "https://github.com/blooop/devlaunch/commit/debe1b9e7561a0f4a7483bf47cbac63935380ab1"
        },
        "date": 1789029919424,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.466034,
            "range": "± 0.099797",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.353261,
            "range": "± 0.012571",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.828144,
            "range": "± 0.096963",
            "unit": "s",
            "extra": "runs=5/5 wall=1.830399s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.352651,
            "range": "± 0.066534",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.485342,
            "range": "± 0.818326",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.268943,
            "range": "± 0.024731",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.900312,
            "range": "± 0.078822",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.097972,
            "range": "± 0.761772",
            "unit": "s",
            "extra": "runs=5/5 wall=9.100145s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "07b20a3a58f0694b321ba5320198395e3b46f4dc",
          "message": "Merge pull request #604 from blooop/docs/agent-facing-dl-contract\n\ndocs: the contract dl keeps for a script or an agent, and a --help pointer to it",
          "timestamp": "2026-09-10T11:53:29+01:00",
          "tree_id": "0ce433eb03fbeecc92fea31e197de778373cd094",
          "url": "https://github.com/blooop/devlaunch/commit/07b20a3a58f0694b321ba5320198395e3b46f4dc"
        },
        "date": 1789037781585,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.049755,
            "range": "± 0.063665",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.232807,
            "range": "± 0.011672",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000052,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.298541,
            "range": "± 0.062777",
            "unit": "s",
            "extra": "runs=5/5 wall=1.300985s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.01776,
            "range": "± 0.166489",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.82578,
            "range": "± 0.446827",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.255085,
            "range": "± 0.016553",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.239565,
            "range": "± 0.061346",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.382518,
            "range": "± 0.497486",
            "unit": "s",
            "extra": "runs=5/5 wall=7.384921s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "77d15ab108011fe2078e4b74b1cf31276eb83c34",
          "message": "Merge pull request #603 from blooop/fix/602-launch-sweeps-the-orphan\n\nfix: a launch blocked on devpod's lock sweeps the orphan and connects",
          "timestamp": "2026-09-10T12:27:20+01:00",
          "tree_id": "12e9d57cc0e083f3977aa9fa16073fbe11b2e708",
          "url": "https://github.com/blooop/devlaunch/commit/77d15ab108011fe2078e4b74b1cf31276eb83c34"
        },
        "date": 1789039829976,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.310227,
            "range": "± 0.057783",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.313742,
            "range": "± 0.014881",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00003,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.663922,
            "range": "± 0.055043",
            "unit": "s",
            "extra": "runs=5/5 wall=1.665639s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.204457,
            "range": "± 0.085148",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.65564,
            "range": "± 0.601335",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.376201,
            "range": "± 0.108691",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.586127,
            "range": "± 0.222142",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.882116,
            "range": "± 0.632276",
            "unit": "s",
            "extra": "runs=5/5 wall=8.883838s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "91a5a05cc07876fab2519bc6f3c1344e759cae67",
          "message": "Merge pull request #607 from blooop/fix/604-agent-contract-page\n\nfix: the agent contract page stated three shapes the code does not produce",
          "timestamp": "2026-09-10T12:33:41+01:00",
          "tree_id": "8ae7703de6a882c215a7201af20708293a9cca94",
          "url": "https://github.com/blooop/devlaunch/commit/91a5a05cc07876fab2519bc6f3c1344e759cae67"
        },
        "date": 1789040186484,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.04859,
            "range": "± 0.07188",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.267738,
            "range": "± 0.009897",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.338782,
            "range": "± 0.066836",
            "unit": "s",
            "extra": "runs=5/5 wall=1.340881s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.021089,
            "range": "± 0.058579",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.943984,
            "range": "± 0.550928",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.174494,
            "range": "± 0.025237",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.329632,
            "range": "± 0.047956",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.51444,
            "range": "± 0.554301",
            "unit": "s",
            "extra": "runs=5/5 wall=7.516429s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4b8593896c5dddfbfa0fcf8f902ed2787c27cb31",
          "message": "Merge pull request #608 from blooop/release/0.42.0\n\nrelease: 0.42.0",
          "timestamp": "2026-09-10T12:39:29+01:00",
          "tree_id": "0808cfc6a4738632e0f0eb060a14ec9553569320",
          "url": "https://github.com/blooop/devlaunch/commit/4b8593896c5dddfbfa0fcf8f902ed2787c27cb31"
        },
        "date": 1789040547601,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.20924,
            "range": "± 0.281683",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.283847,
            "range": "± 0.02265",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000052,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.540645,
            "range": "± 0.279327",
            "unit": "s",
            "extra": "runs=5/5 wall=1.542899s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.172968,
            "range": "± 0.07335",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.025835,
            "range": "± 0.05992",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.272928,
            "range": "± 0.016901",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.598998,
            "range": "± 0.078522",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.028067,
            "range": "± 0.180523",
            "unit": "s",
            "extra": "runs=5/5 wall=8.030425s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8c74022b5417f447affc9033795a21c52a8128cb",
          "message": "Merge pull request #606 from blooop/feat/605-codex-in-a-fresh-workspace\n\nGive a codex launch a codex, and a login to run it with",
          "timestamp": "2026-09-10T12:39:57+01:00",
          "tree_id": "9f6ae7554bbf1ad98c070e059b98fd0bcf001617",
          "url": "https://github.com/blooop/devlaunch/commit/8c74022b5417f447affc9033795a21c52a8128cb"
        },
        "date": 1789040724988,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.172904,
            "range": "± 0.292722",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.272148,
            "range": "± 0.018224",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000054,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.46694,
            "range": "± 0.287845",
            "unit": "s",
            "extra": "runs=5/5 wall=1.469254s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.139545,
            "range": "± 0.03942",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.997782,
            "range": "± 0.42748",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.286121,
            "range": "± 0.023332",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.570039,
            "range": "± 0.095714",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.022591,
            "range": "± 0.400608",
            "unit": "s",
            "extra": "runs=5/5 wall=8.024942s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e3c23fd928a118c3eb4648a069faf618f86edfde",
          "message": "Merge pull request #609 from blooop/release/0.43.0\n\nrelease: 0.43.0",
          "timestamp": "2026-09-10T12:50:19+01:00",
          "tree_id": "faa705dd33464bee3fc594271416b29dc3ff2596",
          "url": "https://github.com/blooop/devlaunch/commit/e3c23fd928a118c3eb4648a069faf618f86edfde"
        },
        "date": 1789041201855,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.958717,
            "range": "± 0.052387",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.266884,
            "range": "± 0.015729",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000032,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.231436,
            "range": "± 0.052923",
            "unit": "s",
            "extra": "runs=5/5 wall=1.233242s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.871447,
            "range": "± 0.03758",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.471799,
            "range": "± 0.787035",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.313923,
            "range": "± 0.112836",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.864273,
            "range": "± 0.114368",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.755965,
            "range": "± 0.817057",
            "unit": "s",
            "extra": "runs=5/5 wall=7.757898s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "30432af73a7bcb40b09159e6bb21e7709b85dadc",
          "message": "Merge pull request #611 from blooop/fix/register-a-devpod-provider-on-first-launch\n\nfix: let a fresh machine open a workspace",
          "timestamp": "2026-09-12T14:24:41+01:00",
          "tree_id": "6c9d54ea84d7793020dc71912aa3c31295e58cc9",
          "url": "https://github.com/blooop/devlaunch/commit/30432af73a7bcb40b09159e6bb21e7709b85dadc"
        },
        "date": 1789219667099,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.387312,
            "range": "± 0.066995",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.343425,
            "range": "± 0.005482",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.742568,
            "range": "± 0.063412",
            "unit": "s",
            "extra": "runs=5/5 wall=1.744887s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.321973,
            "range": "± 0.05216",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.547793,
            "range": "± 0.581005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.37033,
            "range": "± 0.007511",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.817158,
            "range": "± 0.118969",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.054787,
            "range": "± 0.645432",
            "unit": "s",
            "extra": "runs=5/5 wall=9.057183s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "88156dfff829ebefd654570e87ddb887e3273dd7",
          "message": "Merge pull request #612 from blooop/fix/dl-guarantees-a-usable-ssh-auth-sock\n\nfix: give devpod an SSH_AUTH_SOCK it can resolve on a host with no agent",
          "timestamp": "2026-09-12T15:29:55+01:00",
          "tree_id": "283c38f2b05c5691cfc7d3a8bb4c887d341976eb",
          "url": "https://github.com/blooop/devlaunch/commit/88156dfff829ebefd654570e87ddb887e3273dd7"
        },
        "date": 1789223573298,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.344144,
            "range": "± 0.046854",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.333467,
            "range": "± 0.005271",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.684509,
            "range": "± 0.047841",
            "unit": "s",
            "extra": "runs=5/5 wall=1.68675s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.262545,
            "range": "± 0.109841",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.447323,
            "range": "± 0.617906",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.350551,
            "range": "± 0.010484",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.815097,
            "range": "± 0.107638",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.927183,
            "range": "± 0.650625",
            "unit": "s",
            "extra": "runs=5/5 wall=8.929338s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e71c1b42343f11036a970dd17fa10c4c6210bbb4",
          "message": "Merge pull request #613 from blooop/release/0.44.0\n\nrelease: 0.44.0",
          "timestamp": "2026-09-12T15:42:54+01:00",
          "tree_id": "e5c4c3e41baed4774686cc6adc3fba82856157db",
          "url": "https://github.com/blooop/devlaunch/commit/e71c1b42343f11036a970dd17fa10c4c6210bbb4"
        },
        "date": 1789224427167,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.984871,
            "range": "± 0.036365",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.565576,
            "range": "± 0.004487",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 2.556941,
            "range": "± 0.039212",
            "unit": "s",
            "extra": "runs=5/5 wall=2.559043s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 2.018516,
            "range": "± 0.080629",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 5.698784,
            "range": "± 0.790167",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.680913,
            "range": "± 0.015102",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 5.338399,
            "range": "± 0.134846",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 13.543986,
            "range": "± 0.755156",
            "unit": "s",
            "extra": "runs=5/5 wall=13.546306s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d0666a10d417fb9d7c52b74d2d51c5c9b3788233",
          "message": "Merge pull request #614 from blooop/feat/name-the-host-path-a-devcontainer-wanted\n\nfeat: say what a devcontainer asked of this machine when devpod refuses",
          "timestamp": "2026-09-12T16:01:05+01:00",
          "tree_id": "0a2416a9bd3f6e6309f3389a04460bffcd96a84b",
          "url": "https://github.com/blooop/devlaunch/commit/d0666a10d417fb9d7c52b74d2d51c5c9b3788233"
        },
        "date": 1789225431077,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.162942,
            "range": "± 0.089021",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.289273,
            "range": "± 0.018099",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000056,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.445475,
            "range": "± 0.075699",
            "unit": "s",
            "extra": "runs=5/5 wall=1.447686s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.206741,
            "range": "± 0.087284",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.165334,
            "range": "± 0.498013",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.191131,
            "range": "± 0.007264",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.754581,
            "range": "± 0.212038",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.297796,
            "range": "± 0.645479",
            "unit": "s",
            "extra": "runs=5/5 wall=8.300049s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9fa66d700a2e0befc7b2755015c47a39548afdaf",
          "message": "Merge pull request #615 from blooop/release/0.45.0\n\nrelease: 0.45.0",
          "timestamp": "2026-09-12T16:06:55+01:00",
          "tree_id": "eeb8a97c92285187ea08ec7a3d3befbca3eea9be",
          "url": "https://github.com/blooop/devlaunch/commit/9fa66d700a2e0befc7b2755015c47a39548afdaf"
        },
        "date": 1789225793763,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.194517,
            "range": "± 0.153593",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.323588,
            "range": "± 0.026926",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000008",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.540447,
            "range": "± 0.175766",
            "unit": "s",
            "extra": "runs=5/5 wall=1.542201s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.208813,
            "range": "± 0.053727",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.752293,
            "range": "± 0.167529",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.371833,
            "range": "± 0.012335",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.422879,
            "range": "± 0.149329",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.823439,
            "range": "± 0.205009",
            "unit": "s",
            "extra": "runs=5/5 wall=8.825273s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "72b1270bf17650b1a313723db6b15269e0963f57",
          "message": "Merge pull request #616 from blooop/fix-dotfiles-set-options-flag\n\ndl: Suggest the set-options flag devpod actually requires",
          "timestamp": "2026-09-12T17:00:18+01:00",
          "tree_id": "7c6aa00769384ea9daa3ba3722a5588d2f6c4099",
          "url": "https://github.com/blooop/devlaunch/commit/72b1270bf17650b1a313723db6b15269e0963f57"
        },
        "date": 1789229002821,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.272734,
            "range": "± 0.071289",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.318845,
            "range": "± 0.019105",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.597945,
            "range": "± 0.089048",
            "unit": "s",
            "extra": "runs=5/5 wall=1.599647s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.286003,
            "range": "± 0.041373",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.592557,
            "range": "± 0.091516",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.361362,
            "range": "± 0.023617",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.536733,
            "range": "± 0.105693",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.724906,
            "range": "± 0.079709",
            "unit": "s",
            "extra": "runs=5/5 wall=8.726703s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ae13d4a9c4d6660af1c6029cc1a76fd988863234",
          "message": "Merge pull request #619 from blooop/feat/seed-workspace-trust\n\nSeed workspace trust so a new workspace does not re-prompt",
          "timestamp": "2026-09-13T10:39:23+01:00",
          "tree_id": "15f37326da82db96a25514ddb051cc062eccf0ff",
          "url": "https://github.com/blooop/devlaunch/commit/ae13d4a9c4d6660af1c6029cc1a76fd988863234"
        },
        "date": 1789292537533,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.261898,
            "range": "± 0.104517",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.293696,
            "range": "± 0.012292",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000054,
            "range": "± 0.000013",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.589055,
            "range": "± 0.104871",
            "unit": "s",
            "extra": "runs=5/5 wall=1.591754s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.178428,
            "range": "± 0.073357",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.267743,
            "range": "± 0.485138",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.186731,
            "range": "± 0.003839",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.776577,
            "range": "± 0.148308",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.436948,
            "range": "± 0.491635",
            "unit": "s",
            "extra": "runs=5/5 wall=9.440252s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ed7b2acd9406c15423968af6ab3eafb52f62be83",
          "message": "Merge pull request #618 from blooop/wayfinder/devlaunch-472\n\nMake the pixi pointer --prune prints a command that runs, and stop reporting a live cache tag as gone",
          "timestamp": "2026-09-13T13:01:42+01:00",
          "tree_id": "f7cfd85d34fd35572f31b1a775fc044052448fc9",
          "url": "https://github.com/blooop/devlaunch/commit/ed7b2acd9406c15423968af6ab3eafb52f62be83"
        },
        "date": 1789301076766,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.127656,
            "range": "± 0.101298",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.286621,
            "range": "± 0.00782",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000045,
            "range": "± 0.000013",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.424286,
            "range": "± 0.10594",
            "unit": "s",
            "extra": "runs=5/5 wall=1.426327s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.198168,
            "range": "± 0.240803",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.990624,
            "range": "± 0.821427",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.324635,
            "range": "± 0.013107",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.673617,
            "range": "± 0.107",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.000258,
            "range": "± 0.793432",
            "unit": "s",
            "extra": "runs=5/5 wall=9.002526s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "03c52a82c9b98e6e3772d1452c258fd5def70b4c",
          "message": "Merge pull request #620 from blooop/fix/herdr-bin-path-deleted\n\nfix: a herdr upgraded in place took every later tab name with it",
          "timestamp": "2026-09-13T18:21:13+01:00",
          "tree_id": "a83a4d575f81e99a4c8cd5d8686919ab035a9843",
          "url": "https://github.com/blooop/devlaunch/commit/03c52a82c9b98e6e3772d1452c258fd5def70b4c"
        },
        "date": 1789320240593,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.02035,
            "range": "± 0.166129",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.245699,
            "range": "± 0.036296",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000028,
            "range": "± 0.000009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.34682,
            "range": "± 0.164243",
            "unit": "s",
            "extra": "runs=5/5 wall=1.34858s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.978901,
            "range": "± 0.069167",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.886756,
            "range": "± 0.454672",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.280971,
            "range": "± 0.025143",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.941225,
            "range": "± 0.104975",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.073427,
            "range": "± 0.495806",
            "unit": "s",
            "extra": "runs=5/5 wall=8.075435s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e9a0c038802dbb0839ede9671f1245196760967a",
          "message": "Merge pull request #621 from blooop/fix/agent-stdout-purity\n\nfix: a cold launch wrote devpod's build log to the caller's stdout",
          "timestamp": "2026-09-14T22:02:46+01:00",
          "tree_id": "35b025aa7a3225b7e21805f71136272ce29c3416",
          "url": "https://github.com/blooop/devlaunch/commit/e9a0c038802dbb0839ede9671f1245196760967a"
        },
        "date": 1789419936466,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.028021,
            "range": "± 0.100653",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.2639,
            "range": "± 0.023339",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000032,
            "range": "± 0.000009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.292205,
            "range": "± 0.114865",
            "unit": "s",
            "extra": "runs=5/5 wall=1.293844s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.992354,
            "range": "± 0.014992",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.018033,
            "range": "± 0.074738",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.2593,
            "range": "± 0.013928",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.016124,
            "range": "± 0.091065",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.283859,
            "range": "± 0.104722",
            "unit": "s",
            "extra": "runs=5/5 wall=7.285884s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "00b86e1dd245820d28fc8c60bfbcc433217166a6",
          "message": "Merge pull request #622 from blooop/docs/agents-md-driving-dl\n\ndocs: tell AGENTS.md how to drive dl from a script",
          "timestamp": "2026-09-14T22:06:31+01:00",
          "tree_id": "8b4f343bd08bb8040cae914a6ce14c9525dcb9c3",
          "url": "https://github.com/blooop/devlaunch/commit/00b86e1dd245820d28fc8c60bfbcc433217166a6"
        },
        "date": 1789420161169,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.005586,
            "range": "± 0.115128",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.25665,
            "range": "± 0.097989",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000062,
            "range": "± 0.000008",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.2699,
            "range": "± 0.12476",
            "unit": "s",
            "extra": "runs=5/5 wall=1.272242s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.125263,
            "range": "± 0.083656",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.207098,
            "range": "± 0.442677",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.237731,
            "range": "± 0.015326",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.41723,
            "range": "± 0.60513",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.926524,
            "range": "± 0.818389",
            "unit": "s",
            "extra": "runs=5/5 wall=7.928861s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "834b5a82a5396f1a12a17300df87724102907452",
          "message": "Merge pull request #623 from blooop/fix/agent-stderr-verbatim\n\nStop devpod's stream logger from mangling a command's stderr",
          "timestamp": "2026-09-14T22:11:31+01:00",
          "tree_id": "0f647d3fa2a2799652000f21d084034f3f1096dc",
          "url": "https://github.com/blooop/devlaunch/commit/834b5a82a5396f1a12a17300df87724102907452"
        },
        "date": 1789420472332,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.199391,
            "range": "± 0.147356",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.313237,
            "range": "± 0.019851",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.503891,
            "range": "± 0.164488",
            "unit": "s",
            "extra": "runs=5/5 wall=1.50571s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.148851,
            "range": "± 0.091231",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.766511,
            "range": "± 0.451478",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.380088,
            "range": "± 0.093893",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.374039,
            "range": "± 0.085929",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.826097,
            "range": "± 0.476725",
            "unit": "s",
            "extra": "runs=5/5 wall=8.827879s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f88998f54359f2fa29e4b3340d0526eff285b434",
          "message": "Merge pull request #624 from blooop/release/0.49.0\n\nrelease: 0.49.0",
          "timestamp": "2026-09-14T22:17:46+01:00",
          "tree_id": "3ed1de1c8c121cf25501b14b741a2f13ad7cd4fd",
          "url": "https://github.com/blooop/devlaunch/commit/f88998f54359f2fa29e4b3340d0526eff285b434"
        },
        "date": 1789421044333,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.131712,
            "range": "± 0.068359",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.28755,
            "range": "± 0.014054",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000045,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.42235,
            "range": "± 0.070858",
            "unit": "s",
            "extra": "runs=5/5 wall=1.424481s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.108118,
            "range": "± 0.077589",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.158698,
            "range": "± 0.539119",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.184242,
            "range": "± 0.020351",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.584031,
            "range": "± 0.134925",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.954228,
            "range": "± 0.744167",
            "unit": "s",
            "extra": "runs=5/5 wall=7.956325s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4b0582408ee71d59fa65e803bfca601e8abaa695",
          "message": "Merge pull request #626 from blooop/herdr_title\n\nSpell the branch's slashes in the name a tab reads",
          "timestamp": "2026-09-17T15:59:56+01:00",
          "tree_id": "49a7b8ae9122a62edd948bb3f4c28560a73422cb",
          "url": "https://github.com/blooop/devlaunch/commit/4b0582408ee71d59fa65e803bfca601e8abaa695"
        },
        "date": 1789657389435,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.438181,
            "range": "± 0.106477",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.346127,
            "range": "± 0.013407",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.776046,
            "range": "± 0.107332",
            "unit": "s",
            "extra": "runs=5/5 wall=1.778373s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.419566,
            "range": "± 0.060282",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.491637,
            "range": "± 0.107282",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.339323,
            "range": "± 0.031405",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.114565,
            "range": "± 0.240335",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.45501,
            "range": "± 0.223934",
            "unit": "s",
            "extra": "runs=5/5 wall=9.457077s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "86524086a71efd15f94fc92dbb13454fd7b038d8",
          "message": "Merge pull request #627 from blooop/release/0.50.0\n\nrelease: 0.50.0",
          "timestamp": "2026-09-17T16:05:18+01:00",
          "tree_id": "ad84d17ca0c7e66f7294b78e7189668feb72bccc",
          "url": "https://github.com/blooop/devlaunch/commit/86524086a71efd15f94fc92dbb13454fd7b038d8"
        },
        "date": 1789657692542,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.098998,
            "range": "± 0.094346",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.283224,
            "range": "± 0.027321",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000029,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.388613,
            "range": "± 0.07033",
            "unit": "s",
            "extra": "runs=5/5 wall=1.390412s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.037612,
            "range": "± 0.091425",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.084437,
            "range": "± 0.147404",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.248361,
            "range": "± 0.036563",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.125411,
            "range": "± 0.080878",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.469803,
            "range": "± 0.268063",
            "unit": "s",
            "extra": "runs=5/5 wall=7.471602s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0f0b7df4cae5179eb960c5ce0547a672c4c35071",
          "message": "Merge pull request #625 from blooop/herdr_setup\n\nfeat: configure Herdr workspace environments and opt-in editor splits",
          "timestamp": "2026-09-17T17:21:02+01:00",
          "tree_id": "b2bc5199804f012528c70e29b790a117a1ee6405",
          "url": "https://github.com/blooop/devlaunch/commit/0f0b7df4cae5179eb960c5ce0547a672c4c35071"
        },
        "date": 1789662262793,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.294609,
            "range": "± 0.104275",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.306264,
            "range": "± 0.004318",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000039,
            "range": "± 0.000016",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.613875,
            "range": "± 0.103229",
            "unit": "s",
            "extra": "runs=5/5 wall=1.615918s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.181619,
            "range": "± 0.026145",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.549553,
            "range": "± 0.555272",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.383237,
            "range": "± 0.026163",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.699875,
            "range": "± 0.16446",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.815204,
            "range": "± 0.650188",
            "unit": "s",
            "extra": "runs=5/5 wall=8.817458s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cf0d105cfe6102f85d96456ef67feb30990189f2",
          "message": "Merge pull request #629 from blooop/release/0.51.0\n\nrelease: 0.51.0",
          "timestamp": "2026-09-17T17:28:40+01:00",
          "tree_id": "28a582f1f29d61a269f6cfec18f35798edc9528c",
          "url": "https://github.com/blooop/devlaunch/commit/cf0d105cfe6102f85d96456ef67feb30990189f2"
        },
        "date": 1789662696625,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.170445,
            "range": "± 0.039451",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.283068,
            "range": "± 0.01478",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000054,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.475981,
            "range": "± 0.032915",
            "unit": "s",
            "extra": "runs=5/5 wall=1.478274s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.215383,
            "range": "± 0.063355",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.224447,
            "range": "± 0.073819",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.372301,
            "range": "± 0.014794",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.749918,
            "range": "± 0.120457",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.630244,
            "range": "± 0.174842",
            "unit": "s",
            "extra": "runs=5/5 wall=8.632746s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "48299f61a99945a9e8a537c5678c47488cf09ef4",
          "message": "Merge pull request #630 from blooop/title_underscore_628\n\nA tab spells the branch as typed, not as the id has to",
          "timestamp": "2026-09-17T17:42:47+01:00",
          "tree_id": "611766a218d4b76fb0cf9fb5a0a819b7605ff43f",
          "url": "https://github.com/blooop/devlaunch/commit/48299f61a99945a9e8a537c5678c47488cf09ef4"
        },
        "date": 1789663545332,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.197933,
            "range": "± 0.096048",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.305562,
            "range": "± 0.01733",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000008",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.509937,
            "range": "± 0.10052",
            "unit": "s",
            "extra": "runs=5/5 wall=1.511752s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.169747,
            "range": "± 0.057786",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.72968,
            "range": "± 0.243295",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.369684,
            "range": "± 0.056419",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.52845,
            "range": "± 0.165655",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.837206,
            "range": "± 0.323543",
            "unit": "s",
            "extra": "runs=5/5 wall=8.83901s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ffab4fb0ad94a9feabff509690497fd940326496",
          "message": "Merge pull request #631 from blooop/release/0.52.0\n\nrelease: 0.52.0",
          "timestamp": "2026-09-17T17:48:36+01:00",
          "tree_id": "933629f6512665090190c62c67f86849c598537a",
          "url": "https://github.com/blooop/devlaunch/commit/ffab4fb0ad94a9feabff509690497fd940326496"
        },
        "date": 1789663903382,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.269061,
            "range": "± 0.142292",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.299597,
            "range": "± 0.042784",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.630193,
            "range": "± 0.145506",
            "unit": "s",
            "extra": "runs=5/5 wall=1.632004s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.218662,
            "range": "± 0.085824",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.662676,
            "range": "± 0.375112",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.392191,
            "range": "± 0.056225",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.558092,
            "range": "± 0.120047",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.143057,
            "range": "± 0.476124",
            "unit": "s",
            "extra": "runs=5/5 wall=9.144995s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "797465554130d6f6b6b8f8568fadb0ac3d2cffa7",
          "message": "Merge pull request #634 from blooop/herdr_title2\n\nA tab is a name for the workspace, not a rendering of its id",
          "timestamp": "2026-09-18T13:24:57+01:00",
          "tree_id": "c457d418ba9c88f792e5cfb6354a788eae882eed",
          "url": "https://github.com/blooop/devlaunch/commit/797465554130d6f6b6b8f8568fadb0ac3d2cffa7"
        },
        "date": 1789734481562,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.133633,
            "range": "± 0.03999",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.300814,
            "range": "± 0.011551",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000014",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.452725,
            "range": "± 0.040989",
            "unit": "s",
            "extra": "runs=5/5 wall=1.454432s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.13693,
            "range": "± 0.052419",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.878233,
            "range": "± 0.415672",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.432948,
            "range": "± 0.129265",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.246106,
            "range": "± 0.124905",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.770489,
            "range": "± 0.450753",
            "unit": "s",
            "extra": "runs=5/5 wall=8.772281s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a976eef42c69f4c4f5470251aa5b47e583f63f44",
          "message": "Merge pull request #635 from blooop/release/0.53.0\n\nrelease: 0.53.0",
          "timestamp": "2026-09-18T13:30:41+01:00",
          "tree_id": "ead5b0e9c16f38f5d957b3990cb51888b7ce4495",
          "url": "https://github.com/blooop/devlaunch/commit/a976eef42c69f4c4f5470251aa5b47e583f63f44"
        },
        "date": 1789734821305,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.962259,
            "range": "± 0.147711",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.233942,
            "range": "± 0.022455",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.209336,
            "range": "± 0.141411",
            "unit": "s",
            "extra": "runs=5/5 wall=1.210985s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.973421,
            "range": "± 0.032159",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.820713,
            "range": "± 0.710717",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.295956,
            "range": "± 0.125872",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.017364,
            "range": "± 0.229087",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.65741,
            "range": "± 0.82998",
            "unit": "s",
            "extra": "runs=5/5 wall=8.659144s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ed2586471f9d6c209d7d943f9292e3e030dae219",
          "message": "Merge pull request #636 from blooop/test/created_then_opened_by_id\n\ntest: a workspace names itself the same the moment after it is created",
          "timestamp": "2026-09-18T14:50:41+01:00",
          "tree_id": "5ee259ff3ada2ee33c7cfa9402de921a7816616e",
          "url": "https://github.com/blooop/devlaunch/commit/ed2586471f9d6c209d7d943f9292e3e030dae219"
        },
        "date": 1789739615285,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.017275,
            "range": "± 0.111393",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.248255,
            "range": "± 0.029605",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000029,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.253203,
            "range": "± 0.10374",
            "unit": "s",
            "extra": "runs=5/5 wall=1.25505s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.968273,
            "range": "± 0.112069",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.129045,
            "range": "± 0.479369",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.257041,
            "range": "± 0.039659",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.135255,
            "range": "± 0.187871",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.470433,
            "range": "± 0.731902",
            "unit": "s",
            "extra": "runs=5/5 wall=7.47249s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a8a215dab96de0af8392f08cab6df55394e6aa90",
          "message": "Merge pull request #639 from blooop/fix/rm-stale-remote-refs\n\nrm: ask the remote before refusing over unpushed commits (release 0.54.0)",
          "timestamp": "2026-09-25T11:53:40+01:00",
          "tree_id": "e339b7b17b9c4b3722e414541e84394a0452d7c6",
          "url": "https://github.com/blooop/devlaunch/commit/a8a215dab96de0af8392f08cab6df55394e6aa90"
        },
        "date": 1790333799170,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.051557,
            "range": "± 0.058944",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.268117,
            "range": "± 0.038169",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000052,
            "range": "± 0.00001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.330171,
            "range": "± 0.069151",
            "unit": "s",
            "extra": "runs=5/5 wall=1.332497s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.079704,
            "range": "± 0.08262",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.045952,
            "range": "± 0.545803",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.178825,
            "range": "± 0.011851",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.483683,
            "range": "± 0.121399",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.659442,
            "range": "± 0.45102",
            "unit": "s",
            "extra": "runs=5/5 wall=8.662184s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "eefdb4917e34abd47791ce1a3c27face2adff694",
          "message": "Merge pull request #640 from blooop/fix/rc-name-is-workspace-id\n\nfix: name a Remote Control session after the workspace id",
          "timestamp": "2026-09-28T10:17:22+01:00",
          "tree_id": "6f232102c18e6692c9996374e24fda1defb606f9",
          "url": "https://github.com/blooop/devlaunch/commit/eefdb4917e34abd47791ce1a3c27face2adff694"
        },
        "date": 1790587214841,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.211338,
            "range": "± 0.083884",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.256027,
            "range": "± 0.021815",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000051,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.477118,
            "range": "± 0.097994",
            "unit": "s",
            "extra": "runs=5/5 wall=1.479252s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.050132,
            "range": "± 0.036781",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.106486,
            "range": "± 0.272154",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.300969,
            "range": "± 0.012553",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.464205,
            "range": "± 0.107697",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.900295,
            "range": "± 0.35604",
            "unit": "s",
            "extra": "runs=5/5 wall=7.902615s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5a0063ee1e0d179116dbc3d8d40bf059ce5644fc",
          "message": "Merge pull request #641 from blooop/release/0.55.0\n\nrelease: 0.55.0",
          "timestamp": "2026-09-28T10:23:22+01:00",
          "tree_id": "1dac885345c2113846aa057bdc1a9e8b0d03cb51",
          "url": "https://github.com/blooop/devlaunch/commit/5a0063ee1e0d179116dbc3d8d40bf059ce5644fc"
        },
        "date": 1790587595002,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.019213,
            "range": "± 0.085818",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.238865,
            "range": "± 0.014836",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000033,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.260733,
            "range": "± 0.088552",
            "unit": "s",
            "extra": "runs=5/5 wall=1.26261s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.887426,
            "range": "± 0.065703",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.203573,
            "range": "± 0.388812",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.360218,
            "range": "± 0.107608",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.84978,
            "range": "± 0.100891",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.212656,
            "range": "± 0.509837",
            "unit": "s",
            "extra": "runs=5/5 wall=7.214395s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e51ef2287e03490041e4055dbca91b4310bae00a",
          "message": "Merge pull request #642 from blooop/fix/refs-original-is-a-backup\n\nfix: do not count a filter-branch backup as unpushed work",
          "timestamp": "2026-09-28T14:45:31+01:00",
          "tree_id": "8aa2acf05e24681ae1cf7b79256a5bd45d34e590",
          "url": "https://github.com/blooop/devlaunch/commit/e51ef2287e03490041e4055dbca91b4310bae00a"
        },
        "date": 1790603307602,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.257641,
            "range": "± 0.070428",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.279183,
            "range": "± 0.005749",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000015",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.537515,
            "range": "± 0.073335",
            "unit": "s",
            "extra": "runs=5/5 wall=1.539752s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.141426,
            "range": "± 0.063822",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.387096,
            "range": "± 0.346169",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.188186,
            "range": "± 0.004401",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.597836,
            "range": "± 0.120853",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.313388,
            "range": "± 0.213019",
            "unit": "s",
            "extra": "runs=5/5 wall=8.31578s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "149e9a6165eade4146b4c28347c3ff2e9de130ce",
          "message": "Merge pull request #643 from blooop/release/0.55.1\n\nrelease: 0.55.1",
          "timestamp": "2026-09-28T14:45:52+01:00",
          "tree_id": "eb3d0238245c0beba26912a7eebd9770ba040b88",
          "url": "https://github.com/blooop/devlaunch/commit/149e9a6165eade4146b4c28347c3ff2e9de130ce"
        },
        "date": 1790603500011,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.328651,
            "range": "± 0.071446",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.343471,
            "range": "± 0.010554",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000061,
            "range": "± 0.000008",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.668357,
            "range": "± 0.072061",
            "unit": "s",
            "extra": "runs=5/5 wall=1.670619s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.287279,
            "range": "± 0.072673",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.417629,
            "range": "± 0.525368",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.361383,
            "range": "± 0.014458",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.900289,
            "range": "± 0.133596",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.224974,
            "range": "± 0.530934",
            "unit": "s",
            "extra": "runs=5/5 wall=9.227182s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d2f0e5a2713b0d45c6aca33fd1becb1a2061c621",
          "message": "Merge pull request #644 from blooop/tree_launch\n\nfeat: launch from a GitHub branch link",
          "timestamp": "2026-09-28T14:58:58+01:00",
          "tree_id": "5092f9236464fe6c8369f065cb9a205d5e9cf2ec",
          "url": "https://github.com/blooop/devlaunch/commit/d2f0e5a2713b0d45c6aca33fd1becb1a2061c621"
        },
        "date": 1790604113710,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.121096,
            "range": "± 0.107872",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.272397,
            "range": "± 0.011912",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00005,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.402246,
            "range": "± 0.098213",
            "unit": "s",
            "extra": "runs=5/5 wall=1.404423s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.16122,
            "range": "± 0.19135",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.017246,
            "range": "± 0.613047",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.170184,
            "range": "± 0.009362",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.299911,
            "range": "± 0.160242",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.973476,
            "range": "± 0.815169",
            "unit": "s",
            "extra": "runs=5/5 wall=7.975845s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e6f21c0dce903e59beaed4bd80a4ffd4496a340c",
          "message": "Merge pull request #645 from blooop/release/0.56.0\n\nrelease: 0.56.0",
          "timestamp": "2026-09-28T14:59:13+01:00",
          "tree_id": "ea3a9798f340749e0df210ffddbb3abae5305476",
          "url": "https://github.com/blooop/devlaunch/commit/e6f21c0dce903e59beaed4bd80a4ffd4496a340c"
        },
        "date": 1790604291966,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.115965,
            "range": "± 0.121462",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.281354,
            "range": "± 0.167579",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000046,
            "range": "± 0.000011",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.546116,
            "range": "± 0.155732",
            "unit": "s",
            "extra": "runs=5/5 wall=1.548349s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.203923,
            "range": "± 0.176328",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.339683,
            "range": "± 0.418069",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.210356,
            "range": "± 0.011582",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.675378,
            "range": "± 0.174866",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.593802,
            "range": "± 0.501765",
            "unit": "s",
            "extra": "runs=5/5 wall=8.596017s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "35fa764540b775aeaf169241708c66433a4d02f5",
          "message": "Merge pull request #646 from blooop/resume1\n\nfeat: aid resume, and release 0.57.0",
          "timestamp": "2026-09-28T21:17:32+01:00",
          "tree_id": "4d98819af7c9913f3de82e3e8eb797f364496b79",
          "url": "https://github.com/blooop/devlaunch/commit/35fa764540b775aeaf169241708c66433a4d02f5"
        },
        "date": 1790626845456,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.410386,
            "range": "± 0.077221",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.349868,
            "range": "± 0.003885",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000051,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.766965,
            "range": "± 0.077184",
            "unit": "s",
            "extra": "runs=5/5 wall=1.769336s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.346058,
            "range": "± 0.042976",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.298578,
            "range": "± 0.471095",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.401938,
            "range": "± 0.023363",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.067442,
            "range": "± 0.1375",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.815576,
            "range": "± 0.387065",
            "unit": "s",
            "extra": "runs=5/5 wall=9.818356s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6d3e268b65585ba9c96064456c5d733f941f8474",
          "message": "Merge pull request #647 from blooop/fix/picker-term-unset\n\nfix: the picker panicked when TERM named no usable terminal",
          "timestamp": "2026-09-28T22:28:28+01:00",
          "tree_id": "bc2b42299487937c946bb2e18bce8e7633c3b653",
          "url": "https://github.com/blooop/devlaunch/commit/6d3e268b65585ba9c96064456c5d733f941f8474"
        },
        "date": 1790631072718,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.038055,
            "range": "± 0.058635",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.280455,
            "range": "± 0.006512",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.324861,
            "range": "± 0.05784",
            "unit": "s",
            "extra": "runs=5/5 wall=1.326398s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.025493,
            "range": "± 0.039502",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.08028,
            "range": "± 0.042333",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.355728,
            "range": "± 0.007757",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.024399,
            "range": "± 0.197308",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.499019,
            "range": "± 0.238526",
            "unit": "s",
            "extra": "runs=5/5 wall=7.500863s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ca1129cbfcce7dda70a7f8459876c9834b1bfefd",
          "message": "Merge pull request #654 from blooop/release/0.57.1\n\nrelease: 0.57.1",
          "timestamp": "2026-09-29T14:28:35+01:00",
          "tree_id": "cb06fe5473ba395b9072f3069ee54a43bd7880a8",
          "url": "https://github.com/blooop/devlaunch/commit/ca1129cbfcce7dda70a7f8459876c9834b1bfefd"
        },
        "date": 1790688694934,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.193725,
            "range": "± 0.096381",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.28374,
            "range": "± 0.017071",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000046,
            "range": "± 0.000028",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.473265,
            "range": "± 0.092462",
            "unit": "s",
            "extra": "runs=5/5 wall=1.475408s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.149661,
            "range": "± 0.080686",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.257463,
            "range": "± 0.477577",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.203188,
            "range": "± 0.011448",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.65549,
            "range": "± 0.128205",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.178707,
            "range": "± 0.438656",
            "unit": "s",
            "extra": "runs=5/5 wall=8.181041s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6fa42e7e3c430ababffefba709537080fe096c10",
          "message": "Merge pull request #659 from blooop/rm-squash-of-several\n\nfix: rm no longer counts a branch squashed into main as one commit",
          "timestamp": "2026-09-30T16:59:10+01:00",
          "tree_id": "29a3df8be8e2bb8b2dee24be0bc0574c212df478",
          "url": "https://github.com/blooop/devlaunch/commit/6fa42e7e3c430ababffefba709537080fe096c10"
        },
        "date": 1790784128300,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.040241,
            "range": "± 0.095812",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.230573,
            "range": "± 0.009886",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000055,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.274536,
            "range": "± 0.090131",
            "unit": "s",
            "extra": "runs=5/5 wall=1.276882s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.992409,
            "range": "± 0.043862",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.980626,
            "range": "± 0.060422",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.271196,
            "range": "± 0.012021",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.320909,
            "range": "± 0.103345",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.5565,
            "range": "± 0.133097",
            "unit": "s",
            "extra": "runs=5/5 wall=7.55904s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "923108db1fcce5ce70c64f87d64fd37171e2a681",
          "message": "Merge pull request #660 from blooop/release/0.57.2\n\nrelease: 0.57.2",
          "timestamp": "2026-09-30T17:05:23+01:00",
          "tree_id": "b0e5adc6eb12082d4b81bafe81758b190ad16ffd",
          "url": "https://github.com/blooop/devlaunch/commit/923108db1fcce5ce70c64f87d64fd37171e2a681"
        },
        "date": 1790784527653,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.961957,
            "range": "± 0.177867",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.238271,
            "range": "± 0.027889",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000031,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.21626,
            "range": "± 0.196962",
            "unit": "s",
            "extra": "runs=5/5 wall=1.218004s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.921348,
            "range": "± 0.032645",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.783103,
            "range": "± 0.508637",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.26739,
            "range": "± 0.021995",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.874865,
            "range": "± 0.04085",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.736357,
            "range": "± 0.476897",
            "unit": "s",
            "extra": "runs=5/5 wall=7.738276s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "75fa0533c600ca315172e9ce1038981b6277adeb",
          "message": "Merge pull request #657 from blooop/feat/herdr-auto-resume\n\nfeat: herdr reopens aid's agents after a restart",
          "timestamp": "2026-09-30T19:08:06+01:00",
          "tree_id": "1bed4fdc4b9d577f6445e161a3bbab15fe9470f0",
          "url": "https://github.com/blooop/devlaunch/commit/75fa0533c600ca315172e9ce1038981b6277adeb"
        },
        "date": 1790791840460,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.833379,
            "range": "± 0.036322",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.209016,
            "range": "± 0.007476",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.047881,
            "range": "± 0.036318",
            "unit": "s",
            "extra": "runs=5/5 wall=1.049706s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.839588,
            "range": "± 0.048951",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.765371,
            "range": "± 0.076309",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.303065,
            "range": "± 0.082612",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.58926,
            "range": "± 0.121499",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 6.43742,
            "range": "± 0.106389",
            "unit": "s",
            "extra": "runs=5/5 wall=6.439329s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7012aaedb25f38cf2ca11c499d588b5e1c342ed7",
          "message": "Merge pull request #658 from blooop/release/0.58.0\n\nrelease: 0.58.0",
          "timestamp": "2026-09-30T19:09:25+01:00",
          "tree_id": "e75bb167c48ada2028fc5ed3d8a9ce43856b0cc3",
          "url": "https://github.com/blooop/devlaunch/commit/7012aaedb25f38cf2ca11c499d588b5e1c342ed7"
        },
        "date": 1790792019584,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.088285,
            "range": "± 0.032624",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.276445,
            "range": "± 0.008808",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000053,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.364332,
            "range": "± 0.038017",
            "unit": "s",
            "extra": "runs=5/5 wall=1.366684s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.077748,
            "range": "± 0.0686",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.169476,
            "range": "± 0.384348",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.186373,
            "range": "± 0.021698",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.46326,
            "range": "± 0.08444",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.114395,
            "range": "± 0.393554",
            "unit": "s",
            "extra": "runs=5/5 wall=8.116906s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c8c12ceb64a1b9ca4ba78bd0f2fe2c1243c5f327",
          "message": "Merge pull request #662 from blooop/interactive\n\nfeat(aid): pick the agent, model and effort, and paste a whole prompt, and release 0.59.0",
          "timestamp": "2026-09-30T19:54:17+01:00",
          "tree_id": "3cf00961642ee53d1a77d1e760fc2b1728a9314f",
          "url": "https://github.com/blooop/devlaunch/commit/c8c12ceb64a1b9ca4ba78bd0f2fe2c1243c5f327"
        },
        "date": 1790794634593,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.14693,
            "range": "± 0.066484",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.266306,
            "range": "± 0.005007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.419797,
            "range": "± 0.071125",
            "unit": "s",
            "extra": "runs=5/5 wall=1.421943s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.085019,
            "range": "± 0.088106",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.126313,
            "range": "± 0.529281",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.186459,
            "range": "± 0.008774",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.469367,
            "range": "± 0.200187",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.331326,
            "range": "± 0.490201",
            "unit": "s",
            "extra": "runs=5/5 wall=8.333464s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5471bb61a065ff79a6f93342e0b2451527aa3ec0",
          "message": "Merge pull request #664 from blooop/fix/rm-revert-pair\n\nfix: rm no longer counts a commit and the commit that reverts it",
          "timestamp": "2026-10-01T11:26:47+01:00",
          "tree_id": "823f8cada7f413e4fe53abd748cdb657ed410700",
          "url": "https://github.com/blooop/devlaunch/commit/5471bb61a065ff79a6f93342e0b2451527aa3ec0"
        },
        "date": 1790850588043,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.126755,
            "range": "± 0.34817",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.303598,
            "range": "± 0.089274",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000046,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.501665,
            "range": "± 0.331301",
            "unit": "s",
            "extra": "runs=5/5 wall=1.503941s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.132691,
            "range": "± 0.054988",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.151064,
            "range": "± 0.459101",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.141422,
            "range": "± 0.008754",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.542278,
            "range": "± 0.060777",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.997298,
            "range": "± 0.456213",
            "unit": "s",
            "extra": "runs=5/5 wall=7.999666s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f3fa7994ed6c8172152861e3ea3c778f9d244c5f",
          "message": "Merge pull request #665 from blooop/release/0.59.1\n\nrelease: 0.59.1",
          "timestamp": "2026-10-01T11:36:41+01:00",
          "tree_id": "d6c5f07f39a138f0aca80cd49d32baebe19ab442",
          "url": "https://github.com/blooop/devlaunch/commit/f3fa7994ed6c8172152861e3ea3c778f9d244c5f"
        },
        "date": 1790851196137,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.32231,
            "range": "± 0.12302",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.332921,
            "range": "± 0.007833",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.65626,
            "range": "± 0.129542",
            "unit": "s",
            "extra": "runs=5/5 wall=1.658399s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.286578,
            "range": "± 0.03366",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.442299,
            "range": "± 0.72033",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.324495,
            "range": "± 0.006184",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.913914,
            "range": "± 0.091191",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.941715,
            "range": "± 0.793727",
            "unit": "s",
            "extra": "runs=5/5 wall=9.94393s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "db5fec160ae283a6f393c0a5d6cf82249e657a9f",
          "message": "Merge pull request #666 from blooop/fix/aid-pickers-bare-only\n\nfix: aid <workspace> goes straight to the prompt editor again",
          "timestamp": "2026-10-01T11:43:32+01:00",
          "tree_id": "2fe00ee45419668d9dedbe924eda2b9b0d277978",
          "url": "https://github.com/blooop/devlaunch/commit/db5fec160ae283a6f393c0a5d6cf82249e657a9f"
        },
        "date": 1790851592282,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.160166,
            "range": "± 0.039322",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.290092,
            "range": "± 0.005587",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000016",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.449626,
            "range": "± 0.037059",
            "unit": "s",
            "extra": "runs=5/5 wall=1.451467s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.117804,
            "range": "± 0.081709",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.489666,
            "range": "± 0.14383",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.304183,
            "range": "± 0.034736",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.428288,
            "range": "± 0.117117",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.239465,
            "range": "± 0.237549",
            "unit": "s",
            "extra": "runs=5/5 wall=8.2414s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "11d160d0bfc86cdfe7a6b275eb13a5df1225fb17",
          "message": "Merge pull request #667 from blooop/release/0.59.2\n\nrelease: 0.59.2",
          "timestamp": "2026-10-01T14:48:13+01:00",
          "tree_id": "1ae1efd0ddd5c514544793e7c0af7b26b0885f06",
          "url": "https://github.com/blooop/devlaunch/commit/11d160d0bfc86cdfe7a6b275eb13a5df1225fb17"
        },
        "date": 1790862674907,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.191779,
            "range": "± 0.061559",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.296913,
            "range": "± 0.004509",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000011",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.496276,
            "range": "± 0.06422",
            "unit": "s",
            "extra": "runs=5/5 wall=1.498009s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.206605,
            "range": "± 0.137463",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.217385,
            "range": "± 0.061544",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.3191,
            "range": "± 0.023344",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.393515,
            "range": "± 0.099069",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.244229,
            "range": "± 0.227987",
            "unit": "s",
            "extra": "runs=5/5 wall=8.246273s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "319d3b922e7082a0944edacadceb8b833923aa3d",
          "message": "Merge pull request #668 from blooop/fix/orphaned-devpod-up\n\nfix: a devpod up no longer outlives the dl that holds its lock",
          "timestamp": "2026-10-02T17:56:31+01:00",
          "tree_id": "cf2c32441964e499f454f287c7476f06b1ffedbd",
          "url": "https://github.com/blooop/devlaunch/commit/319d3b922e7082a0944edacadceb8b833923aa3d"
        },
        "date": 1790960376894,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.271743,
            "range": "± 0.124658",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.288399,
            "range": "± 0.007796",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000059,
            "range": "± 0.000014",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.562384,
            "range": "± 0.117313",
            "unit": "s",
            "extra": "runs=5/5 wall=1.564492s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.14179,
            "range": "± 0.103705",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.249592,
            "range": "± 0.093116",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.318555,
            "range": "± 0.014491",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.740453,
            "range": "± 0.134702",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.506131,
            "range": "± 0.260326",
            "unit": "s",
            "extra": "runs=5/5 wall=8.508542s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f75d9fdb5cc7b0066e9496c07d449f3e5f740390",
          "message": "Merge pull request #669 from blooop/fix/worktree-count-rules\n\nfix: a worktree line in rm no longer counts commits the clone line clears",
          "timestamp": "2026-10-05T13:40:24+01:00",
          "tree_id": "8b507b3ea140c221a55560472a548d43b08a2814",
          "url": "https://github.com/blooop/devlaunch/commit/f75d9fdb5cc7b0066e9496c07d449f3e5f740390"
        },
        "date": 1791204199563,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.066824,
            "range": "± 0.360086",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.265505,
            "range": "± 0.025511",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.347962,
            "range": "± 0.381081",
            "unit": "s",
            "extra": "runs=5/5 wall=1.349888s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.002345,
            "range": "± 0.043049",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.236059,
            "range": "± 0.316353",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.133618,
            "range": "± 0.025118",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.026247,
            "range": "± 0.093905",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.417206,
            "range": "± 0.300291",
            "unit": "s",
            "extra": "runs=5/5 wall=7.419203s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ff43e499c20d03939954da1553efe510a83a5782",
          "message": "Merge pull request #670 from blooop/fix/stale-agent-lock\n\nfix: rm and --ls --json can tell a dead Claude agent's worktree lock is stale",
          "timestamp": "2026-10-05T13:59:23+01:00",
          "tree_id": "5f57b68352dfa7b7bf85c3f23183fe3445bec25b",
          "url": "https://github.com/blooop/devlaunch/commit/ff43e499c20d03939954da1553efe510a83a5782"
        },
        "date": 1791205348333,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.098835,
            "range": "± 0.151418",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.252928,
            "range": "± 0.103888",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000045,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.358225,
            "range": "± 0.225395",
            "unit": "s",
            "extra": "runs=5/5 wall=1.360299s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.995985,
            "range": "± 0.040021",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.086119,
            "range": "± 0.41739",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.246994,
            "range": "± 0.015032",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.414197,
            "range": "± 0.146313",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.648598,
            "range": "± 0.484111",
            "unit": "s",
            "extra": "runs=5/5 wall=7.650923s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0bc47138f306049c2e1b082dbe7e85d7114bdda0",
          "message": "Merge pull request #671 from blooop/release/0.59.4\n\nrelease: 0.59.4",
          "timestamp": "2026-10-05T14:09:03+01:00",
          "tree_id": "6a2e09765f22e08fccf605fc5c1632d461ac4cf3",
          "url": "https://github.com/blooop/devlaunch/commit/0bc47138f306049c2e1b082dbe7e85d7114bdda0"
        },
        "date": 1791205944929,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.126517,
            "range": "± 0.080866",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.261419,
            "range": "± 0.013032",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.415885,
            "range": "± 0.074349",
            "unit": "s",
            "extra": "runs=5/5 wall=1.418152s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.047559,
            "range": "± 0.074418",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.315157,
            "range": "± 0.451644",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.247861,
            "range": "± 0.010641",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.515247,
            "range": "± 0.095409",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.224157,
            "range": "± 0.474583",
            "unit": "s",
            "extra": "runs=5/5 wall=8.226276s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "765f34e9daf7307ae7bc5627c13a1ef18d7b4d7a",
          "message": "Merge pull request #679 from blooop/dla\n\nfeat: dla is a second name for aid",
          "timestamp": "2026-10-16T14:22:58+02:00",
          "tree_id": "edf895528a324fab6a03394bfa8c23c86ef8f8d1",
          "url": "https://github.com/blooop/devlaunch/commit/765f34e9daf7307ae7bc5627c13a1ef18d7b4d7a"
        },
        "date": 1792153559320,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.051857,
            "range": "± 0.043608",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.253787,
            "range": "± 0.037025",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000015",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.29589,
            "range": "± 0.072951",
            "unit": "s",
            "extra": "runs=5/5 wall=1.298032s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.18749,
            "range": "± 0.133217",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.186004,
            "range": "± 0.500726",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.229423,
            "range": "± 0.015823",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.444773,
            "range": "± 0.047205",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.081858,
            "range": "± 0.493981",
            "unit": "s",
            "extra": "runs=5/5 wall=8.083984s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "34fd58a0db184e610ad9c074ac094e8616ae0ee3",
          "message": "Merge pull request #680 from blooop/release/0.60.0\n\nrelease: 0.60.0",
          "timestamp": "2026-10-16T14:32:04+02:00",
          "tree_id": "fe9b5b8568f2037176354faa7cea36e412d461af",
          "url": "https://github.com/blooop/devlaunch/commit/34fd58a0db184e610ad9c074ac094e8616ae0ee3"
        },
        "date": 1792154104182,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.189233,
            "range": "± 0.091413",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.304263,
            "range": "± 0.006818",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.50634,
            "range": "± 0.093214",
            "unit": "s",
            "extra": "runs=5/5 wall=1.508207s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.11498,
            "range": "± 0.06909",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.463423,
            "range": "± 0.070383",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.326703,
            "range": "± 0.019778",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.458324,
            "range": "± 0.065088",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.381801,
            "range": "± 0.056583",
            "unit": "s",
            "extra": "runs=5/5 wall=8.383758s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f3053c52876319676ad6d0de0b1cd979f0d430ef",
          "message": "Merge pull request #678 from blooop/perf/launch-time\n\nperf: the setup pass runs its stages in subshells, not a bash each",
          "timestamp": "2026-10-16T14:47:55+02:00",
          "tree_id": "e74195eb54f9ede82da7ea5cb604dc4c79d1aa94",
          "url": "https://github.com/blooop/devlaunch/commit/f3053c52876319676ad6d0de0b1cd979f0d430ef"
        },
        "date": 1792155076513,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.317355,
            "range": "± 0.061695",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.288871,
            "range": "± 0.009258",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00005,
            "range": "± 0.000011",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.627446,
            "range": "± 0.06523",
            "unit": "s",
            "extra": "runs=5/5 wall=1.629788s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.155798,
            "range": "± 0.090944",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.404811,
            "range": "± 0.520216",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.304792,
            "range": "± 0.444595",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.575027,
            "range": "± 0.103179",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.13032,
            "range": "± 0.491463",
            "unit": "s",
            "extra": "runs=5/5 wall=9.132666s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "74520540c9884c0d7d586d761f4be58355bc7442",
          "message": "Merge pull request #681 from blooop/release/0.60.1\n\nrelease: 0.60.1",
          "timestamp": "2026-10-16T14:58:29+02:00",
          "tree_id": "f784055e066391d7cd928838a7dc540a14dacfea",
          "url": "https://github.com/blooop/devlaunch/commit/74520540c9884c0d7d586d761f4be58355bc7442"
        },
        "date": 1792155698795,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.047361,
            "range": "± 1.28251",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.259296,
            "range": "± 1.278167",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.328495,
            "range": "± 1.572754",
            "unit": "s",
            "extra": "runs=5/5 wall=1.33016s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.980234,
            "range": "± 0.042339",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.065477,
            "range": "± 0.406106",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.270015,
            "range": "± 0.021903",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.830294,
            "range": "± 0.034361",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.180833,
            "range": "± 0.379753",
            "unit": "s",
            "extra": "runs=5/5 wall=7.182788s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cab770bfcf1eb609bd00a4fe7f778bb6bdc45297",
          "message": "Merge pull request #674 from blooop/feat/stale-image-ls\n\nfeat: dl --ls says which workspaces run an older image",
          "timestamp": "2026-10-16T17:06:51+02:00",
          "tree_id": "25c7ad84bb0ecc513be2e20cf8da901529a8daa2",
          "url": "https://github.com/blooop/devlaunch/commit/cab770bfcf1eb609bd00a4fe7f778bb6bdc45297"
        },
        "date": 1792163378272,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.91573,
            "range": "± 0.031246",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.220924,
            "range": "± 0.020073",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000012",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.145223,
            "range": "± 0.045692",
            "unit": "s",
            "extra": "runs=5/5 wall=1.146978s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.018769,
            "range": "± 0.142349",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.808132,
            "range": "± 0.325134",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.252203,
            "range": "± 0.025244",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.696397,
            "range": "± 0.181793",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 6.840057,
            "range": "± 0.603092",
            "unit": "s",
            "extra": "runs=5/5 wall=6.84193s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8b201657e9a6a4db99b92ca8c42fb569494621e8",
          "message": "Merge pull request #676 from blooop/feat/refresh-stale\n\nfeat: dl --refresh-stale recreates the stale workspaces that are idle",
          "timestamp": "2026-10-16T17:07:22+02:00",
          "tree_id": "54abbc1ade6f5def9a3c4f99e4eb83cf589f0b04",
          "url": "https://github.com/blooop/devlaunch/commit/8b201657e9a6a4db99b92ca8c42fb569494621e8"
        },
        "date": 1792163576158,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.327028,
            "range": "± 0.079255",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.349666,
            "range": "± 0.025121",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000012",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.667505,
            "range": "± 0.077311",
            "unit": "s",
            "extra": "runs=5/5 wall=1.669979s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.268766,
            "range": "± 0.075285",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.482307,
            "range": "± 0.438617",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.234615,
            "range": "± 0.020419",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.932118,
            "range": "± 0.136455",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.129114,
            "range": "± 0.369498",
            "unit": "s",
            "extra": "runs=5/5 wall=9.131376s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a1f07d856429f77246da10e762d4ae7dc752ec49",
          "message": "Merge pull request #683 from blooop/release/0.61.0\n\nrelease: 0.61.0",
          "timestamp": "2026-10-16T17:17:36+02:00",
          "tree_id": "619db218ef7bf40a0c6d39565d06be0237c507d7",
          "url": "https://github.com/blooop/devlaunch/commit/a1f07d856429f77246da10e762d4ae7dc752ec49"
        },
        "date": 1792164034220,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.098508,
            "range": "± 0.068724",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.262796,
            "range": "± 0.007237",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000045,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.362935,
            "range": "± 0.0715",
            "unit": "s",
            "extra": "runs=5/5 wall=1.365247s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.072473,
            "range": "± 0.111701",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.143268,
            "range": "± 0.6536",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.156129,
            "range": "± 0.010765",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.431614,
            "range": "± 0.102064",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.77347,
            "range": "± 0.631449",
            "unit": "s",
            "extra": "runs=5/5 wall=8.77564s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "887a9e60b1a4c8f2e3395878732263f475437449",
          "message": "Merge pull request #685 from blooop/autorm\n\nfeat: dl rmt removes the workspace this herdr tab is named after",
          "timestamp": "2026-10-16T18:39:10+02:00",
          "tree_id": "e7b51c796368430ef11ddd6e5ac5f713b7c6b6fb",
          "url": "https://github.com/blooop/devlaunch/commit/887a9e60b1a4c8f2e3395878732263f475437449"
        },
        "date": 1792168925682,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.348713,
            "range": "± 0.166695",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.279067,
            "range": "± 0.078375",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000062,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.641563,
            "range": "± 0.146478",
            "unit": "s",
            "extra": "runs=5/5 wall=1.643908s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.173004,
            "range": "± 0.080139",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.25943,
            "range": "± 0.448878",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.170287,
            "range": "± 0.008859",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.727436,
            "range": "± 0.05204",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.35818,
            "range": "± 0.382425",
            "unit": "s",
            "extra": "runs=5/5 wall=8.360503s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9af13ca660fbbb6dc5b138d375eb461986fc22a9",
          "message": "Merge pull request #686 from blooop/release/0.62.0\n\nrelease: 0.62.0",
          "timestamp": "2026-10-16T18:51:44+02:00",
          "tree_id": "cab90f9211920b05872013a986d25631c004b608",
          "url": "https://github.com/blooop/devlaunch/commit/9af13ca660fbbb6dc5b138d375eb461986fc22a9"
        },
        "date": 1792169687357,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.200843,
            "range": "± 0.086697",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.295045,
            "range": "± 0.013494",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000055,
            "range": "± 0.000008",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.522264,
            "range": "± 0.078339",
            "unit": "s",
            "extra": "runs=5/5 wall=1.524621s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.178926,
            "range": "± 0.071425",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.262083,
            "range": "± 0.053323",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.158918,
            "range": "± 0.021657",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.619201,
            "range": "± 0.095538",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.264001,
            "range": "± 0.154375",
            "unit": "s",
            "extra": "runs=5/5 wall=8.266513s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6c06ec2b88290dee7852c64d870b28972946065a",
          "message": "Merge pull request #682 from blooop/fix/rm-leaves-compose-containers\n\nfix: remove the compose containers a forgotten workspace left running",
          "timestamp": "2026-10-19T12:56:35+02:00",
          "tree_id": "2faa6b0801bf4654b9936f46d39f18266b02875f",
          "url": "https://github.com/blooop/devlaunch/commit/6c06ec2b88290dee7852c64d870b28972946065a"
        },
        "date": 1792407593204,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.31605,
            "range": "± 0.089089",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.34361,
            "range": "± 0.02418",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.668474,
            "range": "± 0.112016",
            "unit": "s",
            "extra": "runs=5/5 wall=1.670711s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.325617,
            "range": "± 0.106235",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.583654,
            "range": "± 0.575801",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.323011,
            "range": "± 0.011328",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.839019,
            "range": "± 0.073763",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.151065,
            "range": "± 0.550376",
            "unit": "s",
            "extra": "runs=5/5 wall=9.153396s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b03c37e7c670734a9e175ec6f0f32d7eca9426f5",
          "message": "Merge pull request #688 from blooop/release/0.62.1\n\nrelease: 0.62.1",
          "timestamp": "2026-10-19T13:05:54+02:00",
          "tree_id": "184de4c72d867259133ce46d30d8215e42c3e61a",
          "url": "https://github.com/blooop/devlaunch/commit/b03c37e7c670734a9e175ec6f0f32d7eca9426f5"
        },
        "date": 1792408147804,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.204999,
            "range": "± 0.058442",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.302888,
            "range": "± 0.006091",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.520292,
            "range": "± 0.0574",
            "unit": "s",
            "extra": "runs=5/5 wall=1.522138s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.178993,
            "range": "± 0.154285",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.681058,
            "range": "± 0.156935",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.470489,
            "range": "± 0.107793",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.499467,
            "range": "± 0.061192",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.845986,
            "range": "± 0.202831",
            "unit": "s",
            "extra": "runs=5/5 wall=8.847874s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3605600ff8032b069f05bbe5de3450aa745bf3b2",
          "message": "Merge pull request #689 from blooop/feat/dla-replaces-aid\n\nfeat!: dla replaces aid, which is removed",
          "timestamp": "2026-10-22T11:07:09+01:00",
          "tree_id": "a29454ce5de653135be5987e18d921c5762ff166",
          "url": "https://github.com/blooop/devlaunch/commit/3605600ff8032b069f05bbe5de3450aa745bf3b2"
        },
        "date": 1792663816010,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.186946,
            "range": "± 0.11423",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.309223,
            "range": "± 0.005408",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.00002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.50334,
            "range": "± 0.117752",
            "unit": "s",
            "extra": "runs=5/5 wall=1.505619s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.185909,
            "range": "± 0.05012",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.339447,
            "range": "± 0.032154",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.14861,
            "range": "± 0.01227",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.822058,
            "range": "± 0.161664",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.483275,
            "range": "± 0.130036",
            "unit": "s",
            "extra": "runs=5/5 wall=8.48585s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a85e0408116d3b8a4c3f2ba8f4a54dbdb719b6b7",
          "message": "Merge pull request #692 from blooop/release/0.63.0\n\nrelease: 0.63.0",
          "timestamp": "2026-10-22T11:16:11+01:00",
          "tree_id": "bd39d44b528b0619d91e6384a71cb03678c9e255",
          "url": "https://github.com/blooop/devlaunch/commit/a85e0408116d3b8a4c3f2ba8f4a54dbdb719b6b7"
        },
        "date": 1792664356828,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.240876,
            "range": "± 0.064571",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.312958,
            "range": "± 0.009056",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.556423,
            "range": "± 0.061404",
            "unit": "s",
            "extra": "runs=5/5 wall=1.558873s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.216155,
            "range": "± 0.036642",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.4583,
            "range": "± 0.465835",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.141165,
            "range": "± 0.007694",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.866818,
            "range": "± 0.138605",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.675346,
            "range": "± 0.371181",
            "unit": "s",
            "extra": "runs=5/5 wall=8.677821s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "26a6449b8eba44897a7a1620733b98d536b643ca",
          "message": "Merge pull request #695 from blooop/docs/rerecord-3-agent-dla\n\ndocs: re-record 3-agent.gif with dla",
          "timestamp": "2026-10-22T12:05:59+01:00",
          "tree_id": "e6964a9992a1ff08cc0924c137c9a7c91c2c84fb",
          "url": "https://github.com/blooop/devlaunch/commit/26a6449b8eba44897a7a1620733b98d536b643ca"
        },
        "date": 1792667353914,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.283185,
            "range": "± 0.095431",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.327136,
            "range": "± 0.005697",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000034,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.616635,
            "range": "± 0.09984",
            "unit": "s",
            "extra": "runs=5/5 wall=1.618532s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.308233,
            "range": "± 0.032344",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.182418,
            "range": "± 0.086712",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.311849,
            "range": "± 0.006053",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.840921,
            "range": "± 0.096559",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.750217,
            "range": "± 0.101623",
            "unit": "s",
            "extra": "runs=5/5 wall=8.752179s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c77377a98ec283a80f2a7b7d65335e23c6e2d77c",
          "message": "Merge pull request #693 from blooop/ags/rm-workspace-volumes\n\nfeat: a delete removes the volumes only that workspace used",
          "timestamp": "2026-10-22T12:23:42+01:00",
          "tree_id": "9636422f51ab2f3837653381e7172f9ef0ca7556",
          "url": "https://github.com/blooop/devlaunch/commit/c77377a98ec283a80f2a7b7d65335e23c6e2d77c"
        },
        "date": 1792668387644,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.035192,
            "range": "± 0.219878",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.297224,
            "range": "± 0.100483",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00004,
            "range": "± 0.000031",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.34198,
            "range": "± 0.22874",
            "unit": "s",
            "extra": "runs=5/5 wall=1.344603s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.908209,
            "range": "± 0.051317",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.859813,
            "range": "± 0.490374",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.228183,
            "range": "± 0.019589",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.765894,
            "range": "± 0.116672",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 6.853659,
            "range": "± 0.525841",
            "unit": "s",
            "extra": "runs=5/5 wall=6.85558s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "34ebbe41c36e519175515bf6ce594b80ebaab936",
          "message": "Merge pull request #691 from blooop/fix/host-side-trust-merge\n\nfix: merge the Claude trust entry on the host, not with python3",
          "timestamp": "2026-10-22T14:51:48+01:00",
          "tree_id": "22c02e1cf7f535c4848bfaf8a7d7c913942def82",
          "url": "https://github.com/blooop/devlaunch/commit/34ebbe41c36e519175515bf6ce594b80ebaab936"
        },
        "date": 1792677293579,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.161121,
            "range": "± 0.107981",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.285124,
            "range": "± 0.011586",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.00005,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.467003,
            "range": "± 0.111286",
            "unit": "s",
            "extra": "runs=5/5 wall=1.469288s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.071502,
            "range": "± 0.043878",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.176149,
            "range": "± 0.484998",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.134681,
            "range": "± 0.00663",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.675225,
            "range": "± 0.116434",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.044135,
            "range": "± 0.538922",
            "unit": "s",
            "extra": "runs=5/5 wall=8.046462s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "85bf409e3877a1601920d8e133ef9c6fb90f9aaa",
          "message": "Merge pull request #696 from blooop/release/0.63.1\n\nrelease: 0.63.1",
          "timestamp": "2026-10-22T15:02:06+01:00",
          "tree_id": "ba8e6b2cf5a839d9693fd4d04d2e363357b054ef",
          "url": "https://github.com/blooop/devlaunch/commit/85bf409e3877a1601920d8e133ef9c6fb90f9aaa"
        },
        "date": 1792677894821,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.950831,
            "range": "± 0.045313",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.259751,
            "range": "± 0.011486",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000044,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.227144,
            "range": "± 0.035807",
            "unit": "s",
            "extra": "runs=5/5 wall=1.229279s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.997989,
            "range": "± 0.142342",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.956725,
            "range": "± 0.030496",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.255937,
            "range": "± 0.014838",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.010567,
            "range": "± 0.343231",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.110868,
            "range": "± 0.487488",
            "unit": "s",
            "extra": "runs=5/5 wall=7.112831s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "00c6b2f741b7d9c2e67d822347e134e73c8d0ec1",
          "message": "Merge pull request #698 from blooop/fix/trust-merge-followups\n\ntest: close the non-blocking notes from the trust-merge review",
          "timestamp": "2026-10-22T15:55:53+01:00",
          "tree_id": "8d8cc220f37e2f2aae956df5047b250c2ed7ef7f",
          "url": "https://github.com/blooop/devlaunch/commit/00c6b2f741b7d9c2e67d822347e134e73c8d0ec1"
        },
        "date": 1792681138791,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.114402,
            "range": "± 0.058796",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.285503,
            "range": "± 0.001518",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.406038,
            "range": "± 0.058206",
            "unit": "s",
            "extra": "runs=5/5 wall=1.408046s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.141249,
            "range": "± 0.117",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.051328,
            "range": "± 0.532685",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.222825,
            "range": "± 0.016274",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.492257,
            "range": "± 0.084931",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.898667,
            "range": "± 0.568414",
            "unit": "s",
            "extra": "runs=5/5 wall=8.900612s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8e9eba19b9b05d77da127d7320b7cb9db5284927",
          "message": "Merge pull request #697 from blooop/ags/rm-keep-external-volumes\n\nfix: a delete keeps the volumes compose marks external",
          "timestamp": "2026-10-22T16:06:29+01:00",
          "tree_id": "402046f58d097bdb079b7e37a6f21c8287f1780f",
          "url": "https://github.com/blooop/devlaunch/commit/8e9eba19b9b05d77da127d7320b7cb9db5284927"
        },
        "date": 1792681784861,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.440072,
            "range": "± 0.106332",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.342451,
            "range": "± 0.023292",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.79806,
            "range": "± 0.119468",
            "unit": "s",
            "extra": "runs=5/5 wall=1.800122s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.30483,
            "range": "± 0.069192",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.5014,
            "range": "± 0.637153",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.220428,
            "range": "± 0.026718",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.815898,
            "range": "± 0.197074",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.917581,
            "range": "± 0.592812",
            "unit": "s",
            "extra": "runs=5/5 wall=8.919933s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4c5e0a2f17d31f967e00b2160e3d763c9d0dd173",
          "message": "Merge pull request #700 from blooop/ags/volumes-cleanups\n\nrefactor: one ComposeFiles type and a compose_files module",
          "timestamp": "2026-10-23T10:04:14+01:00",
          "tree_id": "56f78c42e1e1fb34c848f1b6e5db53634a244dc3",
          "url": "https://github.com/blooop/devlaunch/commit/4c5e0a2f17d31f967e00b2160e3d763c9d0dd173"
        },
        "date": 1792746452116,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.281,
            "range": "± 0.090019",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.329658,
            "range": "± 0.026175",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.00002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.626595,
            "range": "± 0.112473",
            "unit": "s",
            "extra": "runs=5/5 wall=1.628798s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.308983,
            "range": "± 0.083032",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.41326,
            "range": "± 0.469388",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.276153,
            "range": "± 0.007155",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.900702,
            "range": "± 0.065299",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.932228,
            "range": "± 0.526668",
            "unit": "s",
            "extra": "runs=5/5 wall=8.935153s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d88f066235e77a169a2add7290728f7d5a634c24",
          "message": "Merge pull request #701 from blooop/release/0.63.2\n\nrelease: 0.63.2",
          "timestamp": "2026-10-23T10:22:23+01:00",
          "tree_id": "521c84105b11d85d6418b9551f90e46830c905b8",
          "url": "https://github.com/blooop/devlaunch/commit/d88f066235e77a169a2add7290728f7d5a634c24"
        },
        "date": 1792747551382,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.34634,
            "range": "± 0.04406",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.350864,
            "range": "± 0.00811",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000062,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.700468,
            "range": "± 0.043525",
            "unit": "s",
            "extra": "runs=5/5 wall=1.702614s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.327344,
            "range": "± 0.103754",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.616736,
            "range": "± 0.028047",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.334841,
            "range": "± 0.013762",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 4.057416,
            "range": "± 0.135375",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.338286,
            "range": "± 0.235451",
            "unit": "s",
            "extra": "runs=5/5 wall=9.340632s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "04e2a7f95db005735d7a8e37cbb4d0d2d1202447",
          "message": "Merge pull request #702 from blooop/ags/lifecycle-devpod-list-race\n\ntest: lifecycle goldens no longer race the detached refresh child",
          "timestamp": "2026-10-23T15:24:01+01:00",
          "tree_id": "6efb8510ac32870bf2b20133284bb37e9a144cf8",
          "url": "https://github.com/blooop/devlaunch/commit/04e2a7f95db005735d7a8e37cbb4d0d2d1202447"
        },
        "date": 1792765633277,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.148168,
            "range": "± 0.135125",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.26685,
            "range": "± 0.006823",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000049,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.434365,
            "range": "± 0.132849",
            "unit": "s",
            "extra": "runs=5/5 wall=1.4365s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.189433,
            "range": "± 0.088947",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.32006,
            "range": "± 1.035831",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.15512,
            "range": "± 0.010061",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.558399,
            "range": "± 0.087484",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 9.254093,
            "range": "± 1.048536",
            "unit": "s",
            "extra": "runs=5/5 wall=9.256281s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cd17bd565d1568444c736c1f42a7afa9cc0eee63",
          "message": "Merge pull request #703 from blooop/fix/ca-certificates-emsign-g3\n\nfix: the devcontainer image trusted the compromised emSign G3 root",
          "timestamp": "2026-10-25T19:29:37Z",
          "tree_id": "a7db39a5d8e1f81fa196cbb6a601b84a447004bd",
          "url": "https://github.com/blooop/devlaunch/commit/cd17bd565d1568444c736c1f42a7afa9cc0eee63"
        },
        "date": 1792956759331,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.092872,
            "range": "± 0.092372",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.268347,
            "range": "± 0.004537",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000051,
            "range": "± 0.000009",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.371596,
            "range": "± 0.094832",
            "unit": "s",
            "extra": "runs=5/5 wall=1.373679s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.079087,
            "range": "± 0.097091",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.017171,
            "range": "± 0.449921",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.137774,
            "range": "± 0.005561",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.388496,
            "range": "± 0.043443",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.604253,
            "range": "± 0.372549",
            "unit": "s",
            "extra": "runs=5/5 wall=8.606359s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a5e2010eb53d1d8d31129e8755aa8018167454e0",
          "message": "Merge pull request #708 from blooop/chore/devcontainer-ubuntu-26.04\n\nchore: build the dev container on Ubuntu 26.04 with pixi 0.83.0",
          "timestamp": "2026-10-25T21:04:31Z",
          "tree_id": "966fbedbfa80f8f0c2e02b9245a462597faabb8a",
          "url": "https://github.com/blooop/devlaunch/commit/a5e2010eb53d1d8d31129e8755aa8018167454e0"
        },
        "date": 1792962461642,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.222072,
            "range": "± 0.110208",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.299467,
            "range": "± 0.011609",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.553751,
            "range": "± 0.108607",
            "unit": "s",
            "extra": "runs=5/5 wall=1.555455s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.134852,
            "range": "± 0.03613",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.558179,
            "range": "± 0.197232",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.314619,
            "range": "± 0.043437",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.461298,
            "range": "± 0.128645",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.633533,
            "range": "± 0.265993",
            "unit": "s",
            "extra": "runs=5/5 wall=8.635357s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "de598c43d97d3e8c64797c30be9250f3178eb38b",
          "message": "Merge pull request #709 from blooop/fix/704-quiet-hostname-stage\n\nSay a hostname that cannot be set without reading as a fault",
          "timestamp": "2026-10-25T21:20:00Z",
          "tree_id": "6affc8010f8e81dad864ea0c41451fa08f04c248",
          "url": "https://github.com/blooop/devlaunch/commit/de598c43d97d3e8c64797c30be9250f3178eb38b"
        },
        "date": 1792963368631,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.056603,
            "range": "± 0.191661",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.245935,
            "range": "± 0.039625",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000028,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.308667,
            "range": "± 0.22392",
            "unit": "s",
            "extra": "runs=5/5 wall=1.310171s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.910096,
            "range": "± 0.035752",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.311648,
            "range": "± 0.812979",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.252924,
            "range": "± 0.026352",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 1.862295,
            "range": "± 0.119113",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 6.538743,
            "range": "± 0.773706",
            "unit": "s",
            "extra": "runs=5/5 wall=6.540827s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c8371f78431c42b7b9e325e587688cb373317cdd",
          "message": "Merge pull request #715 from blooop/fix/devcontainer-dind-moby-false\n\nfix(devcontainer): install Docker CE, not moby, on Ubuntu 26.04",
          "timestamp": "2026-10-25T21:31:49Z",
          "tree_id": "8fc5bf910bc737861fff1131037f10607903caf6",
          "url": "https://github.com/blooop/devlaunch/commit/c8371f78431c42b7b9e325e587688cb373317cdd"
        },
        "date": 1792964054103,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.832605,
            "range": "± 0.048208",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.19332,
            "range": "± 0.01",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.02266,
            "range": "± 0.05331",
            "unit": "s",
            "extra": "runs=5/5 wall=1.024297s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.810872,
            "range": "± 0.051832",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.03494,
            "range": "± 0.466056",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.218732,
            "range": "± 0.009646",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 1.768523,
            "range": "± 0.046202",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 5.923622,
            "range": "± 0.422006",
            "unit": "s",
            "extra": "runs=5/5 wall=5.925301s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "48516c80db6332c0ef3d2d56bc9da33b63b285ef",
          "message": "Merge pull request #710 from blooop/fix/706-fallback-image\n\nfix: pass [worktree] fallback_image to devpod, default to the shared image",
          "timestamp": "2026-10-25T21:47:48Z",
          "tree_id": "03e1c7db4e3656d0143f0d22a88d8d022444239f",
          "url": "https://github.com/blooop/devlaunch/commit/48516c80db6332c0ef3d2d56bc9da33b63b285ef"
        },
        "date": 1792965035851,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.953749,
            "range": "± 0.023673",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.229752,
            "range": "± 0.020107",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.190094,
            "range": "± 0.030942",
            "unit": "s",
            "extra": "runs=5/5 wall=1.192424s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.905545,
            "range": "± 0.069812",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.867881,
            "range": "± 0.594521",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.184722,
            "range": "± 0.011778",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.212343,
            "range": "± 0.543157",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.03307,
            "range": "± 0.957336",
            "unit": "s",
            "extra": "runs=5/5 wall=7.035322s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "98e5c2edd8815bba7a1c04380eb75348ac1582dd",
          "message": "Merge pull request #711 from blooop/fix/707-devpod-devcontainer-json\n\nfix: dl rm no longer counts the files devpod writes into a clone as work",
          "timestamp": "2026-10-25T22:10:10Z",
          "tree_id": "61cb706999720a496e3db5ea285b7709fa884e27",
          "url": "https://github.com/blooop/devlaunch/commit/98e5c2edd8815bba7a1c04380eb75348ac1582dd"
        },
        "date": 1792966363071,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.882064,
            "range": "± 0.049604",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.225131,
            "range": "± 0.015093",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000015",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.135323,
            "range": "± 0.061305",
            "unit": "s",
            "extra": "runs=5/5 wall=1.136917s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.800078,
            "range": "± 0.020267",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.98594,
            "range": "± 0.124478",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.24163,
            "range": "± 0.015727",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 1.889673,
            "range": "± 0.055298",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 5.951552,
            "range": "± 0.189585",
            "unit": "s",
            "extra": "runs=5/5 wall=5.953262s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "22845e10ff51dd8a298c8718bcdee0bcc8a1168b",
          "message": "Merge pull request #713 from blooop/fix/705-damaged-devpod-record\n\nfix: name a devpod record devpod cannot load, once (#705)",
          "timestamp": "2026-10-25T22:21:12Z",
          "tree_id": "d5791ce314f5aff403004b4057e7a4d61ed8881d",
          "url": "https://github.com/blooop/devlaunch/commit/22845e10ff51dd8a298c8718bcdee0bcc8a1168b"
        },
        "date": 1792967068552,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.281612,
            "range": "± 0.04293",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.328566,
            "range": "± 0.006411",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.616716,
            "range": "± 0.039227",
            "unit": "s",
            "extra": "runs=5/5 wall=1.618766s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.227211,
            "range": "± 0.04077",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.613839,
            "range": "± 0.883417",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.324309,
            "range": "± 0.029599",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.825966,
            "range": "± 0.142025",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.805763,
            "range": "± 0.892464",
            "unit": "s",
            "extra": "runs=5/5 wall=8.807918s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "39859ccb9bb511b6b82f0e59b040b8d1c9dc5a12",
          "message": "Merge pull request #712 from blooop/docs/dl-ready-repos\n\ndocs: how to make a repository dl-ready",
          "timestamp": "2026-10-25T22:36:40Z",
          "tree_id": "7e86306288e14af36826321bdb5e242fda19bf97",
          "url": "https://github.com/blooop/devlaunch/commit/39859ccb9bb511b6b82f0e59b040b8d1c9dc5a12"
        },
        "date": 1792967987392,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.144085,
            "range": "± 0.031722",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.283829,
            "range": "± 0.00899",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000058,
            "range": "± 0.000008",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.434571,
            "range": "± 0.025405",
            "unit": "s",
            "extra": "runs=5/5 wall=1.436685s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.161813,
            "range": "± 0.115384",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.378699,
            "range": "± 0.794981",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.289209,
            "range": "± 0.008455",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.850142,
            "range": "± 0.153827",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.450237,
            "range": "± 0.82099",
            "unit": "s",
            "extra": "runs=5/5 wall=8.452256s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f1e4c7de8ebb752a437aa8b76c37b8ab358cbed5",
          "message": "Merge pull request #716 from blooop/release/0.64.0\n\nrelease: 0.64.0",
          "timestamp": "2026-10-25T23:04:46Z",
          "tree_id": "78d4acd00aeec5277ee92303526a4f5b3fa5fe21",
          "url": "https://github.com/blooop/devlaunch/commit/f1e4c7de8ebb752a437aa8b76c37b8ab358cbed5"
        },
        "date": 1792969683097,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.256735,
            "range": "± 0.09555",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.328203,
            "range": "± 0.005865",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000048,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.595946,
            "range": "± 0.098927",
            "unit": "s",
            "extra": "runs=5/5 wall=1.59828s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.24508,
            "range": "± 0.086421",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.606985,
            "range": "± 0.489719",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.271533,
            "range": "± 0.012511",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.753049,
            "range": "± 0.089312",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.143602,
            "range": "± 0.416468",
            "unit": "s",
            "extra": "runs=5/5 wall=8.145968s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7d63632c1615d7894742a50abd248fe6f36ae6d9",
          "message": "Merge pull request #717 from blooop/update_docs\n\nrelease: 0.64.1, with a herdr docs page and dl rmt in --help",
          "timestamp": "2026-10-30T14:31:41Z",
          "tree_id": "fe6e431c5025aa830599c71c68e89d8e361cd10f",
          "url": "https://github.com/blooop/devlaunch/commit/7d63632c1615d7894742a50abd248fe6f36ae6d9"
        },
        "date": 1793370879710,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.203271,
            "range": "± 0.087567",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.292957,
            "range": "± 0.006377",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.516068,
            "range": "± 0.087632",
            "unit": "s",
            "extra": "runs=5/5 wall=1.518325s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.256079,
            "range": "± 0.089121",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.997787,
            "range": "± 0.54737",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.136972,
            "range": "± 0.438055",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.490197,
            "range": "± 0.10381",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.891147,
            "range": "± 0.780961",
            "unit": "s",
            "extra": "runs=5/5 wall=7.893402s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "353f97b8b1f9cfd3eed0bebf9b2a7e607bc478d8",
          "message": "Merge pull request #714 from blooop/dependabot/github_actions/prefix-dev/setup-pixi-0.11.2\n\nchore(deps): bump prefix-dev/setup-pixi from 0.10.2 to 0.11.2",
          "timestamp": "2026-10-30T14:49:54Z",
          "tree_id": "e30fbe491820768e8c2991c6d69ed4aeb70b4887",
          "url": "https://github.com/blooop/devlaunch/commit/353f97b8b1f9cfd3eed0bebf9b2a7e607bc478d8"
        },
        "date": 1793371952415,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.953824,
            "range": "± 0.113631",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.230569,
            "range": "± 0.013938",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000038,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.187555,
            "range": "± 0.120046",
            "unit": "s",
            "extra": "runs=5/5 wall=1.189227s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.917377,
            "range": "± 0.054787",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.296597,
            "range": "± 0.137341",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.241278,
            "range": "± 0.016099",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.052639,
            "range": "± 0.10675",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 6.634901,
            "range": "± 0.165357",
            "unit": "s",
            "extra": "runs=5/5 wall=6.636698s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "86081facb8866a368f41371ffcf0a16baf615359",
          "message": "Merge pull request #718 from blooop/fix/reset-keyboard-modes\n\nfix(terminal): reset modifyOtherKeys and focus after each session",
          "timestamp": "2026-10-31T11:45:56Z",
          "tree_id": "ba5f2f175e8c31d777f8a8bc2a4d27a6cdde7d62",
          "url": "https://github.com/blooop/devlaunch/commit/86081facb8866a368f41371ffcf0a16baf615359"
        },
        "date": 1793447353124,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.369446,
            "range": "± 0.086308",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.355306,
            "range": "± 0.004401",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000007",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.733665,
            "range": "± 0.087074",
            "unit": "s",
            "extra": "runs=5/5 wall=1.735812s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.379866,
            "range": "± 0.045589",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.726316,
            "range": "± 0.546224",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.251788,
            "range": "± 0.035119",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.921343,
            "range": "± 0.080028",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.380614,
            "range": "± 0.521203",
            "unit": "s",
            "extra": "runs=5/5 wall=8.383033s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3765ecdbb04b1e42c39a5a287307a9b8238ac247",
          "message": "Merge pull request #719 from blooop/fix/compose-volume-leak\n\nfix(rm): Remove compose volumes of a workspace whose containers are gone",
          "timestamp": "2026-11-18T11:33:43Z",
          "tree_id": "8067246011bd039bb5f58c9391699481eef3888e",
          "url": "https://github.com/blooop/devlaunch/commit/3765ecdbb04b1e42c39a5a287307a9b8238ac247"
        },
        "date": 1795001764483,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.912554,
            "range": "± 0.051645",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.232954,
            "range": "± 0.007319",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.152085,
            "range": "± 0.058268",
            "unit": "s",
            "extra": "runs=5/5 wall=1.153801s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.899576,
            "range": "± 0.02314",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.253066,
            "range": "± 0.04318",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.121011,
            "range": "± 0.01172",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 1.962424,
            "range": "± 0.061927",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 5.230674,
            "range": "± 0.115344",
            "unit": "s",
            "extra": "runs=5/5 wall=5.232416s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6cdd3200bdbf764e6ab7297eacf2497117dda113",
          "message": "Merge pull request #722 from blooop/release/0.64.3\n\nrelease: 0.64.3",
          "timestamp": "2026-11-18T11:43:07Z",
          "tree_id": "e85dab91baef2bed26ccba15489a636e5686b725",
          "url": "https://github.com/blooop/devlaunch/commit/6cdd3200bdbf764e6ab7297eacf2497117dda113"
        },
        "date": 1795002359540,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.942713,
            "range": "± 0.212923",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.230343,
            "range": "± 0.025387",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000008",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.224443,
            "range": "± 0.201253",
            "unit": "s",
            "extra": "runs=5/5 wall=1.22598s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.927556,
            "range": "± 0.025351",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.228242,
            "range": "± 0.473456",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.243804,
            "range": "± 0.019403",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.141293,
            "range": "± 0.192618",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 6.619056,
            "range": "± 0.411575",
            "unit": "s",
            "extra": "runs=5/5 wall=6.62087s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "222bd2910dea4a29e642e45a6636ce0d0a8ace25",
          "message": "Merge pull request #723 from blooop/ags/events-log\n\nfeat(events): Append one JSON line per launch to an event log",
          "timestamp": "2026-11-21T19:25:36Z",
          "tree_id": "04f2a82c2ca1f9c2e7b65ca59992aae2e7de6b2e",
          "url": "https://github.com/blooop/devlaunch/commit/222bd2910dea4a29e642e45a6636ce0d0a8ace25"
        },
        "date": 1795289271518,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.914138,
            "range": "± 0.076339",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.241146,
            "range": "± 0.013565",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.152214,
            "range": "± 0.070808",
            "unit": "s",
            "extra": "runs=5/5 wall=1.154042s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.91733,
            "range": "± 0.023829",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.219243,
            "range": "± 0.562981",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.115712,
            "range": "± 0.009752",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 1.959416,
            "range": "± 0.05508",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 5.287042,
            "range": "± 0.514821",
            "unit": "s",
            "extra": "runs=5/5 wall=5.288949s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a02b4c97798c721a8fbe2a15a741efa30c3cfca6",
          "message": "Merge pull request #724 from blooop/release/0.65.0\n\nrelease: 0.65.0",
          "timestamp": "2026-11-21T19:36:53Z",
          "tree_id": "fd214aaa0baf73ea0e29ca1c1fb2645836ddb1c7",
          "url": "https://github.com/blooop/devlaunch/commit/a02b4c97798c721a8fbe2a15a741efa30c3cfca6"
        },
        "date": 1795289954144,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 0.932881,
            "range": "± 0.056722",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.23242,
            "range": "± 0.006291",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000026,
            "range": "± 0.000001",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.163406,
            "range": "± 0.058012",
            "unit": "s",
            "extra": "runs=5/5 wall=1.165201s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.89306,
            "range": "± 0.061296",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.195612,
            "range": "± 0.494909",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.101399,
            "range": "± 0.005766",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 1.936598,
            "range": "± 0.044498",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 5.130611,
            "range": "± 0.556639",
            "unit": "s",
            "extra": "runs=5/5 wall=5.132324s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a82505eb06b51a06aeb3fab94e77c32897ff7275",
          "message": "Merge pull request #725 from blooop/dependabot/github_actions/prefix-dev/setup-pixi-0.11.3\n\nchore(deps): bump prefix-dev/setup-pixi from 0.11.2 to 0.11.3",
          "timestamp": "2026-12-09T13:22:34Z",
          "tree_id": "85cd0f21d9233dfb7487ef37ec13c32e8004b34c",
          "url": "https://github.com/blooop/devlaunch/commit/a82505eb06b51a06aeb3fab94e77c32897ff7275"
        },
        "date": 1796822774507,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.299309,
            "range": "± 0.058413",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.334763,
            "range": "± 0.012983",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000039,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.64081,
            "range": "± 0.070639",
            "unit": "s",
            "extra": "runs=5/5 wall=1.642969s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.283863,
            "range": "± 0.039604",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 4.168844,
            "range": "± 0.342804",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.270834,
            "range": "± 0.113339",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.931687,
            "range": "± 0.171959",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.753528,
            "range": "± 0.445726",
            "unit": "s",
            "extra": "runs=5/5 wall=8.755697s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "47ad9204c4afd6852fe37e6dadb8b86913600e6e",
          "message": "Merge pull request #720 from blooop/fix/ls-unpushed-check-quadratic\n\nperf(unsaved): Ask the copy rule once per branch, not once per remote ref",
          "timestamp": "2026-12-09T13:30:01Z",
          "tree_id": "e89de514298ee681803cc1fd9e24d21231dd58f7",
          "url": "https://github.com/blooop/devlaunch/commit/47ad9204c4afd6852fe37e6dadb8b86913600e6e"
        },
        "date": 1796823160657,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.080543,
            "range": "± 0.132718",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.271268,
            "range": "± 0.011028",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000037,
            "range": "± 0.000002",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.377989,
            "range": "± 0.130537",
            "unit": "s",
            "extra": "runs=5/5 wall=1.3798s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.990564,
            "range": "± 0.030878",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.482178,
            "range": "± 0.077386",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.252088,
            "range": "± 0.010816",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.272175,
            "range": "± 0.061519",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.042015,
            "range": "± 0.106002",
            "unit": "s",
            "extra": "runs=5/5 wall=7.043838s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "18e0ac46d1cfa2a380553e1e72f0dfe0b8b84ee0",
          "message": "Merge pull request #648 from blooop/fix/agent-socket-private-directory\n\nfix: the placeholder agent socket gets a directory of its own",
          "timestamp": "2026-12-09T13:31:39Z",
          "tree_id": "3407ab721d586390cf07e5d9695a8b433cc62187",
          "url": "https://github.com/blooop/devlaunch/commit/18e0ac46d1cfa2a380553e1e72f0dfe0b8b84ee0"
        },
        "date": 1796823357175,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.458306,
            "range": "± 0.056524",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.404243,
            "range": "± 0.025683",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000047,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.878484,
            "range": "± 0.062445",
            "unit": "s",
            "extra": "runs=5/5 wall=1.880861s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.428685,
            "range": "± 0.032004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.786342,
            "range": "± 0.049989",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.227825,
            "range": "± 0.020746",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.171959,
            "range": "± 0.131993",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.652203,
            "range": "± 0.152401",
            "unit": "s",
            "extra": "runs=5/5 wall=8.654423s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4a938ca111c79b55bef9664a0b5ec900766654e3",
          "message": "Merge pull request #721 from blooop/perf/squash-rule-cost\n\nperf(unsaved): merge only the squash pairs that can pass",
          "timestamp": "2026-12-09T13:38:47Z",
          "tree_id": "48377a00d44c6b7d451957a59334b2dec49b8920",
          "url": "https://github.com/blooop/devlaunch/commit/4a938ca111c79b55bef9664a0b5ec900766654e3"
        },
        "date": 1796823706977,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.309341,
            "range": "± 0.141089",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.330021,
            "range": "± 0.199781",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000058,
            "range": "± 0.000015",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.647763,
            "range": "± 0.339661",
            "unit": "s",
            "extra": "runs=5/5 wall=1.650505s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.218372,
            "range": "± 0.063395",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.224532,
            "range": "± 0.034903",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.143936,
            "range": "± 0.007567",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.710935,
            "range": "± 0.337238",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.197824,
            "range": "± 0.353446",
            "unit": "s",
            "extra": "runs=5/5 wall=7.200326s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "21fbe7b30f19229ac15cc3216b0d6e3a9db32c43",
          "message": "Merge pull request #726 from blooop/release/0.66.0\n\nrelease: 0.66.0",
          "timestamp": "2026-12-09T13:49:55Z",
          "tree_id": "4d54eb2bdf344614e0a3299dd43af1f70a265d5b",
          "url": "https://github.com/blooop/devlaunch/commit/21fbe7b30f19229ac15cc3216b0d6e3a9db32c43"
        },
        "date": 1796824374396,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.229307,
            "range": "± 0.098993",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.283822,
            "range": "± 0.008653",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000015",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.522054,
            "range": "± 0.098212",
            "unit": "s",
            "extra": "runs=5/5 wall=1.524412s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.259047,
            "range": "± 0.086135",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.379032,
            "range": "± 0.104441",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.271295,
            "range": "± 0.050561",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.645061,
            "range": "± 0.198853",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.549111,
            "range": "± 0.228728",
            "unit": "s",
            "extra": "runs=5/5 wall=7.551415s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "70c79a97678c43cbf671c650dc9185ee085e4815",
          "message": "Merge pull request #562 from blooop/fix/560-name-the-arm-agent-126\n\nfix: name the agent binary devpod picked from a hostname (#560 section 3)",
          "timestamp": "2026-12-09T17:06:17Z",
          "tree_id": "eafb76f1f7664f4a6dba98d94f72c7baf427802c",
          "url": "https://github.com/blooop/devlaunch/commit/70c79a97678c43cbf671c650dc9185ee085e4815"
        },
        "date": 1796836167359,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.17548,
            "range": "± 0.078345",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.284601,
            "range": "± 0.007712",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000029,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.479139,
            "range": "± 0.083057",
            "unit": "s",
            "extra": "runs=5/5 wall=1.48116s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.17428,
            "range": "± 0.081213",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.59938,
            "range": "± 0.518205",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.204509,
            "range": "± 0.097443",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.488613,
            "range": "± 0.067768",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.668913,
            "range": "± 0.476992",
            "unit": "s",
            "extra": "runs=5/5 wall=7.67136s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0780800ae5fb3f2faf243ea485cf87de7b9d54d8",
          "message": "Merge pull request #656 from blooop/feat/herdr-setup-kit\n\ndl --herdr-setup installs the whole Herdr kit",
          "timestamp": "2026-12-09T17:20:50Z",
          "tree_id": "dc8900e22209d1a7e75219ef8c0e25c23d854b4a",
          "url": "https://github.com/blooop/devlaunch/commit/0780800ae5fb3f2faf243ea485cf87de7b9d54d8"
        },
        "date": 1796837022517,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.180919,
            "range": "± 0.170836",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.311516,
            "range": "± 0.007415",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000003",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.501892,
            "range": "± 0.175607",
            "unit": "s",
            "extra": "runs=5/5 wall=1.503756s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.115909,
            "range": "± 0.039062",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.880355,
            "range": "± 0.636012",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.338721,
            "range": "± 0.012863",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.555849,
            "range": "± 0.032527",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.89952,
            "range": "± 0.631236",
            "unit": "s",
            "extra": "runs=5/5 wall=7.901534s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e14c26648647c905d8e70b49583c03f77070c3da",
          "message": "Merge pull request #579 from blooop/feat/576-live-launch-progress\n\nfeat: a cold launch says it is alive while devpod has stopped saying anything",
          "timestamp": "2026-12-09T17:34:45Z",
          "tree_id": "891969e06a0d0737cdfd2931eb8f1e85f2fbf6d2",
          "url": "https://github.com/blooop/devlaunch/commit/e14c26648647c905d8e70b49583c03f77070c3da"
        },
        "date": 1796837880163,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.533231,
            "range": "± 0.078063",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.375588,
            "range": "± 0.126597",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000042,
            "range": "± 0.000005",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.937298,
            "range": "± 0.051449",
            "unit": "s",
            "extra": "runs=5/5 wall=1.939688s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.344736,
            "range": "± 0.066631",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.914941,
            "range": "± 0.114953",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.326069,
            "range": "± 0.023615",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 3.168055,
            "range": "± 0.064234",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 8.837887,
            "range": "± 0.158609",
            "unit": "s",
            "extra": "runs=5/5 wall=8.840371s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fcc6bee4332917197ccb655a5b36042243d39a16",
          "message": "Merge pull request #699 from blooop/fix/path-leaf-workspace-id\n\nfix: name a path spec's workspace with devpod's own ToID rule",
          "timestamp": "2026-12-09T17:35:27Z",
          "tree_id": "a1ce0b11de5358c5d4bc8a4a3d3d9d3518249aaa",
          "url": "https://github.com/blooop/devlaunch/commit/fcc6bee4332917197ccb655a5b36042243d39a16"
        },
        "date": 1796838070027,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.168946,
            "range": "± 0.152572",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.295972,
            "range": "± 0.011732",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000041,
            "range": "± 0.000004",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.44614,
            "range": "± 0.15306",
            "unit": "s",
            "extra": "runs=5/5 wall=1.448241s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.103651,
            "range": "± 0.065914",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.735238,
            "range": "± 0.276954",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.192426,
            "range": "± 0.033664",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.490252,
            "range": "± 0.157135",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.453313,
            "range": "± 0.400215",
            "unit": "s",
            "extra": "runs=5/5 wall=7.455457s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b5f9365db95468cc4b00c200fa7d7404ece4f5b6",
          "message": "Merge pull request #728 from blooop/takeover/649-from-ref\n\nfeat: `--from <branch>` cuts a new branch from a base you name",
          "timestamp": "2026-12-10T09:25:22Z",
          "tree_id": "55145f21a709c3c232eafff9f9e0e6286fa11ed2",
          "url": "https://github.com/blooop/devlaunch/commit/b5f9365db95468cc4b00c200fa7d7404ece4f5b6"
        },
        "date": 1796894885202,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.044877,
            "range": "± 0.052615",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.27334,
            "range": "± 0.008664",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000025,
            "range": "± 0.000012",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.334204,
            "range": "± 0.052807",
            "unit": "s",
            "extra": "runs=5/5 wall=1.336004s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 0.983415,
            "range": "± 0.040471",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 2.892458,
            "range": "± 0.539698",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.272529,
            "range": "± 0.024485",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.18713,
            "range": "± 0.130941",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 6.635331,
            "range": "± 0.547754",
            "unit": "s",
            "extra": "runs=5/5 wall=6.636972s v0.26.1, Linux-X64"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "blooop@gmail.com",
            "name": "Austin Gregg-Smith",
            "username": "blooop"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9f538b2aec3e94890c172b9755a0bd04d9af7df4",
          "message": "Merge pull request #730 from blooop/dependabot/github_actions/prefix-dev/setup-pixi-0.11.4\n\nchore(deps): bump prefix-dev/setup-pixi from 0.11.3 to 0.11.4",
          "timestamp": "2027-01-01T15:41:40Z",
          "tree_id": "6a8aa3a8f4ed7c9bc512c5a0500b46eb1d6c232a",
          "url": "https://github.com/blooop/devlaunch/commit/9f538b2aec3e94890c172b9755a0bd04d9af7df4"
        },
        "date": 1798818316045,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "warm / attach",
            "value": 1.253066,
            "range": "± 0.108322",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / devpod-up",
            "value": 0.313789,
            "range": "± 0.007278",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / host-prep",
            "value": 0.000043,
            "range": "± 0.000006",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "warm / total",
            "value": 1.569694,
            "range": "± 0.10486",
            "unit": "s",
            "extra": "runs=5/5 wall=1.572089s v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / attach",
            "value": 1.328523,
            "range": "± 0.12384",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / devpod-up",
            "value": 3.316488,
            "range": "± 0.069319",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / host-prep",
            "value": 0.166925,
            "range": "± 0.013651",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / tools",
            "value": 2.708194,
            "range": "± 0.130091",
            "unit": "s",
            "extra": "runs=5/5 v0.26.1, Linux-X64"
          },
          {
            "name": "cold-recreate / total",
            "value": 7.50467,
            "range": "± 0.179662",
            "unit": "s",
            "extra": "runs=5/5 wall=7.507236s v0.26.1, Linux-X64"
          }
        ]
      }
    ]
  }
}