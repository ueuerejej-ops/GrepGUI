use eframe::egui::{self};
use rfd::FileDialog;
use std::{ path::PathBuf, sync::mpsc};

use std::process::Command;


use crate::grep::grep;
use crate::grep::SearchResult;
mod grep;


struct MyApp{
    selected_path: Option<PathBuf>,
    search_result: Option<SearchResult>,
    find_text: String,
    rx: mpsc::Receiver<PathBuf>,
        tx: mpsc::Sender< PathBuf>,
}

impl Default for MyApp{
    fn default() -> Self {
        let (tx,rx) = mpsc::channel();
        Self { selected_path: None, find_text: "".to_string() ,rx,tx,search_result: None}
    }
}


fn main(){
    let options = eframe::NativeOptions::default();

    eframe::run_native("grep gui", options, Box::new(|c| Box::new(MyApp::default())));

}


impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui|{
             while let std::result::Result::Ok(path) = self.rx.try_recv(){
                if path.extension().and_then(|ext| ext.to_str()) == Some("txt") {
                self.selected_path = Some(path);
                self.search_result = None; 
            } else {
                self.selected_path = None;
            }
                }
           if ui.button("pick txt file").clicked(){
             let tx = self.tx.clone();
            std::thread::spawn(move ||{
                     if let Some(path) = FileDialog::new().pick_file(){
                      let _ =   tx.send(path);
                     }
            });
           }
if let Some(path) = &self.selected_path {

                   ui.label(format!("file to find: {:?}", path));
                }else{
                    ui.label("choose only .txt");
                }


        ui.label("what to find");

        ui.text_edit_multiline(&mut self.find_text);

if !self.find_text.is_empty(){
    if let Some(path) = &self.selected_path{
          if let std::result::Result::Ok(res) = grep(path, self.find_text.clone()){
                 self.search_result  = Some(res);
          }else{
            self.search_result = None;
          }
    }
} else if self.find_text.is_empty() {
                self.search_result = None; 
            }
       if let (Some(path),Some(res)) = (&self.selected_path,&self.search_result){
        ui.label(format!(
                            "MATCH FOUND! Line: {}, Column: {}",
                            res.line, res.column
                        ));

    if ui.button("Open this line in Vs code").clicked() {
                      let file_position = format!("{}:{}:{}", path.display(), res.line, res.column);

    Command::new("code")
        .arg("--goto")
        .arg(file_position)
        .spawn()
        .expect("Failed to open VS Code");
                        }
       }
        });

        
    }
}