№ GrepGUI


## 🚀 Features

* **Search while typing:** Finds text in real-time as you type in the input field.
* **Smart Coordinates:** Calculates the exact line and column of the match.
* **Instant Jump:** Gives you a button to open the file in VS Code exactly at the found position.


## ⚙️ How it works

1. Select a `.txt` file using the native file dialog.
2. Type what you want to find in the input field.
3. If a match is found, click the "Open this line in VS Code" button to teleport into your editor.

## 🛠 Tech Stack

* **Rust** (Core logic)
* **egui** (Immediate-mode GUI)
* **rfd** (Native file dialogs)
* **std::process::Command** (OS integration with VS Code)

## 📦 Run

```bash
cargo runGUI

