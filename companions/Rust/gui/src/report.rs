use anyhow::Result;

const TOAST: &str = "mitsuki:";

pub fn report(outcome: Result<Option<&str>>) -> Result<()> {
    match outcome {
        Ok(Some(message)) => println!("{TOAST} {message}"),
        Ok(None) => {}
        Err(e) => {
            println!("{TOAST} {e}");
            return Err(e);
        }
    }
    Ok(())
}
