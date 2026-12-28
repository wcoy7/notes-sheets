# Omabinder Community Templates

This branch powers the **Online Templates** gallery inside [Omabinder](https://github.com/wcoy7/omabinder).

## Publish a template

1. Fork this repository and switch to the `templates` branch.
2. Add your template file inside `templates/`:
   - **Notes:** `.md` Markdown file
   - **Slide Decks:** `.json` matching `SlideDeck`
   - **Flash Cards:** `.json` matching `FlashCardDeck`
   - **Spreadsheets:** `.json` matching `Sheet`
3. Add an entry to `index.json`:

```json
{
  "id": "my-template",
  "name": "My Template",
  "category": "Work",
  "author": "your-github-handle",
  "kind": "note",
  "description": "Short description of what it includes.",
  "file": "templates/my-template.md"
}
```

4. Open a Pull Request targeting the `templates` branch. Once merged, it appears automatically in Omabinder's **Online Templates** gallery.
