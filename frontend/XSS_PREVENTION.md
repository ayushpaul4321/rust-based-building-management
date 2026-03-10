# XSS Prevention in Campus Building Management Frontend

## Overview

This document explains how the Campus Building Management frontend prevents Cross-Site Scripting (XSS) attacks through Yew's built-in HTML escaping mechanisms.

## Yew's Built-in XSS Protection

Yew automatically escapes all user-generated content rendered through the `html!` macro. This means that any text content inserted into the DOM is treated as plain text, not as HTML or JavaScript code.

### How It Works

When you use the `html!` macro with text interpolation:

```rust
html! {
    <p>{ user_input }</p>
}
```

Yew automatically escapes special HTML characters:
- `<` becomes `&lt;`
- `>` becomes `&gt;`
- `&` becomes `&amp;`
- `"` becomes `&quot;`
- `'` becomes `&#x27;`

This ensures that even if a user enters malicious input like `<script>alert('XSS')</script>`, it will be rendered as plain text rather than executed as code.

## User-Generated Content in Our Application

The following fields accept user input and are protected by Yew's automatic escaping:

1. **Building Name** (`building.name`)
   - Displayed in: Building cards (h3 element)
   - Protection: Automatic HTML escaping

2. **Building Address** (`building.address`)
   - Displayed in: Building cards (p element)
   - Protection: Automatic HTML escaping

3. **Building Description** (`building.description`)
   - Displayed in: Building cards (p element)
   - Protection: Automatic HTML escaping

4. **Error Messages** (`self.error`)
   - Displayed in: Error message component
   - Protection: Automatic HTML escaping

## Testing XSS Prevention

### Manual Testing Steps

To verify XSS prevention, follow these steps:

1. Start the backend server:
   ```bash
   cd backend
   cargo run
   ```

2. Start the frontend development server:
   ```bash
   cd frontend
   trunk serve
   ```

3. Open the application in a browser (typically http://localhost:8080)

4. Click "Create Building" and enter the following test inputs:

   **Test Case 1: Script Tag Injection**
   - Name: `<script>alert('XSS')</script>`
   - Type: Academic
   - Address: `123 Test St`
   - Capacity: 100
   - Floors: 3
   - Year Built: 2020
   - Description: `<script>alert('XSS in description')</script>`

   **Expected Result**: The building is created and displayed with the script tags visible as plain text. No JavaScript alert appears.

   **Test Case 2: HTML Tag Injection**
   - Name: `<h1>Fake Heading</h1>`
   - Type: Hostel
   - Address: `<b>Bold Address</b>`
   - Capacity: 200
   - Floors: 5
   - Year Built: 2021
   - Description: `<img src=x onerror=alert('XSS')>`

   **Expected Result**: All HTML tags are displayed as plain text. No image error or alert appears.

   **Test Case 3: Event Handler Injection**
   - Name: `Building <img src=x onerror=alert('XSS')>`
   - Type: Academic
   - Address: `<a href="javascript:alert('XSS')">Click me</a>`
   - Capacity: 300
   - Floors: 4
   - Year Built: 2022
   - Description: `<div onload=alert('XSS')>Test</div>`

   **Expected Result**: All content is displayed as plain text. No JavaScript execution occurs.

   **Test Case 4: Special Characters**
   - Name: `Test & "Quotes" <Tags>`
   - Type: Academic
   - Address: `123 Main St & Co.`
   - Capacity: 150
   - Floors: 2
   - Year Built: 2023
   - Description: `Description with & and "quotes" and <brackets>`

   **Expected Result**: All special characters are properly escaped and displayed correctly.

### Verification Checklist

- [ ] Script tags in name field are displayed as text, not executed
- [ ] Script tags in description field are displayed as text, not executed
- [ ] HTML tags in address field are displayed as text, not rendered
- [ ] Event handlers (onerror, onload, etc.) are not executed
- [ ] JavaScript URLs are not executed
- [ ] Special characters (&, <, >, ", ') are properly escaped
- [ ] No JavaScript alerts or console errors appear during testing
- [ ] Browser DevTools shows escaped HTML entities in the DOM

## Additional Security Measures

### 1. Content Security Policy (CSP)

Consider adding CSP headers to the backend to further restrict what scripts can run:

```rust
// In backend/src/main.rs
use actix_web::middleware::DefaultHeaders;

HttpServer::new(move || {
    App::new()
        .wrap(
            DefaultHeaders::new()
                .add(("Content-Security-Policy", "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'"))
        )
        // ... rest of configuration
})
```

### 2. Input Validation

While Yew prevents XSS through escaping, we also validate input on both client and server:

- **Client-side**: Form validation in `BuildingManager::validate_form()`
- **Server-side**: Validation in `backend/src/models.rs` validation functions

### 3. HTTPS Only

In production, ensure all communication uses HTTPS to prevent man-in-the-middle attacks.

## Conclusion

The Campus Building Management frontend is protected against XSS attacks through:

1. **Yew's automatic HTML escaping** - All user content is escaped by default
2. **No use of `dangerously_set_inner_html`** - We never bypass Yew's escaping
3. **Input validation** - Both client and server validate input format
4. **Type safety** - Rust's type system prevents many injection vulnerabilities

**Requirement Validation**: This implementation satisfies Requirement 12.6: "THE System SHALL escape HTML content in the Frontend to prevent XSS attacks"
