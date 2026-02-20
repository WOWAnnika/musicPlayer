use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::fs::File;
use std::io::BufReader;
use std::{io};


pub struct AudioControl {
    _stream: OutputStream,
    handle: OutputStreamHandle,
    sink: Sink,
}

impl AudioControl {
    pub fn new() -> Self {
        let (_stream, handle) = OutputStream::try_default().unwrap();
        let sink = Sink::try_new(&handle).unwrap();

        Self {
            _stream,
            handle,
            sink,
        }
    }


    //afspilling af lyd fil
    pub fn play(&self, path: &str) -> Result<Option<()>, String> {
        //Tjekker om vores fil eksistere
        if !std::path::Path::new(path).exists() {
            return Ok(None);
        }

        //Stopper tidligere sang hvis den ikke er færdig
        self.sink.stop();

        //åbner filen
        let file = File::open(path).map_err(|e| format!("Kunne ikke åbne filen! {}", e))?;

        let source = Decoder::new(BufReader::new(file))
            .map_err(|e| format!("Kunne ikke dekode lyd: {}", e))?;

        self.sink.append(source);
        self.sink.play();

        Ok(Some(()))

    }

    pub fn pause(&self) {
        self.sink.pause();
    }

    pub fn stop(&self) {
        self.sink.stop();
    }

}


fn main() {
    let audio = AudioControl::new();
    loop {
        println!("Velkommen! Hvilken music vil du gerne hører? \
        \n1. Cyberpunk\
        \n2. Folk music\
        \n3. Beep Boops\
        \n4. Ny musik!\
        \n5. Pause/fortsæt\
        \n6. Stop sangen\
        \n7. Afslut");

        let mut input = String::new();
        io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

        match input.trim() {
            "1" => handle_play(&audio, "sounds/cyberpunk.wav"),
            "2" => handle_play(&audio, "sounds/folkmusic.wav"),
            "3" => handle_play(&audio, "sounds/beepboop.wav"),
            "4" => handle_play(&audio, "sounds/nymusic.wav"),
            "5" => {
                if audio.sink.is_paused() {
                    audio.sink.play(); // Resume
                    println!("Fortsat!");
                } else {
                    audio.pause(); // Pause
                    println!("Pauset!");
                }
            },
            "6" => {
                audio.stop();
                println!("Musikken er stoppet");
            },
            "7" => {
                println!("Programmet lukker :)");
                break;}
            _ => println!("Ugyldigt valg"),
        };
    }

}

//håndtere svar fra vores play, som fejl
fn handle_play(audio: &AudioControl, path: &str) {
    match audio.play(path) {
        //hvis en fil bliver afspillet
        Ok(Some(())) => println!("Spiller musik!"),
        //ingen fil
        Ok(None) => println!("Filen findes ikke: {}", path),
        //der sker en fejl
        Err(e) => println!("Fejl: {}", e),
    }
}



