# Languages

Whisper understands about 99 languages, with accuracy that varies widely between them. Eqho shows all 99, tiered
honestly, and lets you switch language mid-dictation from the under-pill bar.

- **Tuned for dictation (13):** tested in Eqho. English, Spanish, Mandarin, Japanese, Korean, Vietnamese, Arabic,
  Ukrainian, French, German, Portuguese, Russian, Italian.
- **Strong (20):** strong published Whisper accuracy, lightly tested in Eqho. Dutch, Polish, Turkish, Swedish, Danish,
  Norwegian, Finnish, Czech, Romanian, Hungarian, Greek, Bulgarian, Croatian, Slovak, Catalan, Hindi, Indonesian,
  Malay, Thai, Hebrew.
- **Experimental (66):** everything else Whisper knows, from Afrikaans to Yoruba. Error rates vary widely, so expect
  rough output, and tell us how it goes.

Any language other than English needs a multilingual model, such as `large-v3-turbo`, `large-v3-turbo-q5`,
`small-q5`, `base-q5` or `medium` in the Models tab. English-only models (`.en` and `distil`) show a warning if you
pair them with another language.
