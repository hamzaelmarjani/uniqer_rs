use uniqer_rs::{Uniqer, UniqerError};

fn main() -> Result<(), UniqerError> {
    // 1. Alphanumeric ID (letters + numbers), custom length is 16
    let id = Uniqer::new().with_length(16).unique_id()?;
    println!("Alphanumeric ID: {}", id);

    // 2. Numeric-only ID
    let num_id = Uniqer::new().unique_number()?;
    println!("Numeric ID:      {}", num_id);

    // 3. Alphabetic-only ID (no numbers)
    let text_id = Uniqer::new().unique_id_no_numbers()?;
    println!("Alphabetic ID:   {}", text_id);

    // 4. UUID v1 (time-based)
    let uuid_v1 = Uniqer::new().uuidv1()?;
    println!("UUID v1:         {}", uuid_v1);

    // 5. UUID v4 (random)
    let uuid_v4 = Uniqer::new().uuidv4()?;
    println!("UUID v4:         {}", uuid_v4);

    // 6. UUID v7 (time-based, sortable)
    let uuid_v7 = Uniqer::new().uuidv7()?;
    println!("UUID v7:         {}", uuid_v7);

    Ok(())
}
