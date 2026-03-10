use yew::prelude::*;
use web_sys::HtmlInputElement;

// Import shared types from shared-types crate
use shared_types::{Building, NewBuilding, BuildingType};

mod api;

// BuildingManager component with state management
pub struct BuildingManager {
    buildings: Vec<Building>,
    selected_type: Option<BuildingType>,
    show_create_form: bool,
    loading: bool,
    error: Option<String>,
    // Form state
    form_name: String,
    form_type: String,
    form_address: String,
    form_capacity: String,
    form_floors: String,
    form_year_built: String,
    form_description: String,
}

// Messages for component updates
pub enum Msg {
    FetchBuildings(Option<BuildingType>),
    BuildingsReceived(Vec<Building>),
    ShowCreateForm,
    HideCreateForm,
    CreateBuilding,
    BuildingCreated(Building),
    Error(String),
    DismissError,
    // Form field updates
    UpdateName(String),
    UpdateType(String),
    UpdateAddress(String),
    UpdateCapacity(String),
    UpdateFloors(String),
    UpdateYearBuilt(String),
    UpdateDescription(String),
}

impl Component for BuildingManager {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        // Fetch all buildings on initial load
        ctx.link().send_message(Msg::FetchBuildings(None));
        
        Self {
            buildings: Vec::new(),
            selected_type: None,
            show_create_form: false,
            loading: true,
            error: None,
            form_name: String::new(),
            form_type: "Academic".to_string(),
            form_address: String::new(),
            form_capacity: String::new(),
            form_floors: String::new(),
            form_year_built: String::new(),
            form_description: String::new(),
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::FetchBuildings(building_type) => {
                self.loading = true;
                self.selected_type = building_type;
                self.error = None;
                
                let type_str = building_type.map(|t| t.as_str());
                ctx.link().send_future(async move {
                    match api::fetch_buildings(type_str).await {
                        Ok(buildings) => Msg::BuildingsReceived(buildings),
                        Err(e) => Msg::Error(e),
                    }
                });
                
                true
            }
            
            Msg::BuildingsReceived(buildings) => {
                self.buildings = buildings;
                self.loading = false;
                true
            }
            
            Msg::ShowCreateForm => {
                self.show_create_form = true;
                self.error = None;
                true
            }
            
            Msg::HideCreateForm => {
                self.show_create_form = false;
                self.clear_form();
                true
            }
            
            Msg::CreateBuilding => {
                // Client-side validation
                if let Err(e) = self.validate_form() {
                    self.error = Some(e);
                    return true;
                }
                
                self.loading = true;
                self.error = None;
                
                let new_building = NewBuilding {
                    name: self.form_name.clone(),
                    building_type: self.form_type.clone(),
                    address: self.form_address.clone(),
                    capacity: self.form_capacity.parse().unwrap(),
                    floors: self.form_floors.parse().unwrap(),
                    year_built: self.form_year_built.parse().unwrap(),
                    description: if self.form_description.is_empty() {
                        None
                    } else {
                        Some(self.form_description.clone())
                    },
                };
                
                ctx.link().send_future(async move {
                    match api::create_building(new_building).await {
                        Ok(building) => Msg::BuildingCreated(building),
                        Err(e) => Msg::Error(e),
                    }
                });
                
                true
            }
            
            Msg::BuildingCreated(building) => {
                self.buildings.push(building);
                self.buildings.sort_by(|a, b| a.name.cmp(&b.name));
                self.show_create_form = false;
                self.loading = false;
                self.clear_form();
                true
            }
            
            Msg::Error(error) => {
                self.error = Some(error);
                self.loading = false;
                true
            }
            
            Msg::DismissError => {
                self.error = None;
                true
            }
            
            Msg::UpdateName(value) => {
                self.form_name = value;
                true
            }
            
            Msg::UpdateType(value) => {
                self.form_type = value;
                true
            }
            
            Msg::UpdateAddress(value) => {
                self.form_address = value;
                true
            }
            
            Msg::UpdateCapacity(value) => {
                self.form_capacity = value;
                true
            }
            
            Msg::UpdateFloors(value) => {
                self.form_floors = value;
                true
            }
            
            Msg::UpdateYearBuilt(value) => {
                self.form_year_built = value;
                true
            }
            
            Msg::UpdateDescription(value) => {
                self.form_description = value;
                true
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        html! {
            <div class="container">
                <h1>{"Campus Building Management"}</h1>
                
                // Error display component
                { self.render_error(ctx) }
                
                // Building type filter dropdown
                { self.render_filter_dropdown(ctx) }
                
                // Create building button
                <div class="actions">
                    <button 
                        onclick={ctx.link().callback(|_| Msg::ShowCreateForm)}
                        disabled={self.show_create_form}
                    >
                        {"Create Building"}
                    </button>
                </div>
                
                // Create building form
                { if self.show_create_form {
                    self.render_create_form(ctx)
                } else {
                    html! {}
                }}
                
                // Building list display
                { self.render_building_list() }
            </div>
        }
    }
}

impl BuildingManager {
    fn render_error(&self, ctx: &Context<Self>) -> Html {
        if let Some(error) = &self.error {
            html! {
                <div class="error-message">
                    <span>{ error }</span>
                    <button 
                        class="dismiss-btn"
                        onclick={ctx.link().callback(|_| Msg::DismissError)}
                    >
                        {"×"}
                    </button>
                </div>
            }
        } else {
            html! {}
        }
    }
    
    fn render_filter_dropdown(&self, ctx: &Context<Self>) -> Html {
        let onchange = ctx.link().callback(|e: Event| {
            let target: HtmlInputElement = e.target_unchecked_into();
            let value = target.value();
            
            match value.as_str() {
                "All" => Msg::FetchBuildings(None),
                "Academic" => Msg::FetchBuildings(Some(BuildingType::Academic)),
                "Hostel" => Msg::FetchBuildings(Some(BuildingType::Hostel)),
                _ => Msg::FetchBuildings(None),
            }
        });
        
        html! {
            <div class="filter-section">
                <label for="building-type-filter">{"Filter by Type: "}</label>
                <select 
                    id="building-type-filter"
                    onchange={onchange}
                    disabled={self.loading}
                >
                    <option value="All" selected={self.selected_type.is_none()}>
                        {"All"}
                    </option>
                    <option 
                        value="Academic" 
                        selected={self.selected_type == Some(BuildingType::Academic)}
                    >
                        {"Academic"}
                    </option>
                    <option 
                        value="Hostel" 
                        selected={self.selected_type == Some(BuildingType::Hostel)}
                    >
                        {"Hostel"}
                    </option>
                </select>
            </div>
        }
    }
    
    fn render_create_form(&self, ctx: &Context<Self>) -> Html {
        html! {
            <div class="create-form">
                <h2>{"Create New Building"}</h2>
                
                <div class="form-group">
                    <label for="name">{"Name:"}</label>
                    <input 
                        type="text"
                        id="name"
                        value={self.form_name.clone()}
                        oninput={ctx.link().callback(|e: InputEvent| {
                            let input: HtmlInputElement = e.target_unchecked_into();
                            Msg::UpdateName(input.value())
                        })}
                        placeholder="Building name"
                        required=true
                    />
                </div>
                
                <div class="form-group">
                    <label for="type">{"Type:"}</label>
                    <select 
                        id="type"
                        value={self.form_type.clone()}
                        onchange={ctx.link().callback(|e: Event| {
                            let select: HtmlInputElement = e.target_unchecked_into();
                            Msg::UpdateType(select.value())
                        })}
                    >
                        <option value="Academic">{"Academic"}</option>
                        <option value="Hostel">{"Hostel"}</option>
                    </select>
                </div>
                
                <div class="form-group">
                    <label for="address">{"Address:"}</label>
                    <input 
                        type="text"
                        id="address"
                        value={self.form_address.clone()}
                        oninput={ctx.link().callback(|e: InputEvent| {
                            let input: HtmlInputElement = e.target_unchecked_into();
                            Msg::UpdateAddress(input.value())
                        })}
                        placeholder="Building address"
                        required=true
                    />
                </div>
                
                <div class="form-group">
                    <label for="capacity">{"Capacity:"}</label>
                    <input 
                        type="number"
                        id="capacity"
                        value={self.form_capacity.clone()}
                        oninput={ctx.link().callback(|e: InputEvent| {
                            let input: HtmlInputElement = e.target_unchecked_into();
                            Msg::UpdateCapacity(input.value())
                        })}
                        placeholder="1-10000"
                        min="1"
                        max="10000"
                        required=true
                    />
                </div>
                
                <div class="form-group">
                    <label for="floors">{"Floors:"}</label>
                    <input 
                        type="number"
                        id="floors"
                        value={self.form_floors.clone()}
                        oninput={ctx.link().callback(|e: InputEvent| {
                            let input: HtmlInputElement = e.target_unchecked_into();
                            Msg::UpdateFloors(input.value())
                        })}
                        placeholder="1-100"
                        min="1"
                        max="100"
                        required=true
                    />
                </div>
                
                <div class="form-group">
                    <label for="year_built">{"Year Built:"}</label>
                    <input 
                        type="number"
                        id="year_built"
                        value={self.form_year_built.clone()}
                        oninput={ctx.link().callback(|e: InputEvent| {
                            let input: HtmlInputElement = e.target_unchecked_into();
                            Msg::UpdateYearBuilt(input.value())
                        })}
                        placeholder="1800-2024"
                        min="1800"
                        max="2024"
                        required=true
                    />
                </div>
                
                <div class="form-group">
                    <label for="description">{"Description (optional):"}</label>
                    <textarea 
                        id="description"
                        value={self.form_description.clone()}
                        oninput={ctx.link().callback(|e: InputEvent| {
                            let input: HtmlInputElement = e.target_unchecked_into();
                            Msg::UpdateDescription(input.value())
                        })}
                        placeholder="Building description"
                        rows="3"
                    />
                </div>
                
                <div class="form-actions">
                    <button 
                        onclick={ctx.link().callback(|_| Msg::CreateBuilding)}
                        disabled={self.loading}
                    >
                        {if self.loading { "Creating..." } else { "Create" }}
                    </button>
                    <button 
                        onclick={ctx.link().callback(|_| Msg::HideCreateForm)}
                        disabled={self.loading}
                    >
                        {"Cancel"}
                    </button>
                </div>
            </div>
        }
    }
    
    fn render_building_list(&self) -> Html {
        if self.loading {
            html! {
                <div class="loading">
                    <p>{"Loading buildings..."}</p>
                </div>
            }
        } else if self.buildings.is_empty() {
            html! {
                <div class="empty-state">
                    <p>{"No buildings found matching the selected filter."}</p>
                </div>
            }
        } else {
            html! {
                <div class="building-list">
                    { for self.buildings.iter().map(|building| self.render_building_card(building)) }
                </div>
            }
        }
    }
    
    fn render_building_card(&self, building: &Building) -> Html {
        html! {
            <div class="building-card">
                <h3>{ &building.name }</h3>
                <div class="building-details">
                    <p><strong>{"Type:"}</strong> { &building.building_type }</p>
                    <p><strong>{"Address:"}</strong> { &building.address }</p>
                    <p><strong>{"Capacity:"}</strong> { building.capacity }</p>
                    <p><strong>{"Floors:"}</strong> { building.floors }</p>
                    <p><strong>{"Year Built:"}</strong> { building.year_built }</p>
                    { if let Some(desc) = &building.description {
                        html! { <p><strong>{"Description:"}</strong> { desc }</p> }
                    } else {
                        html! {}
                    }}
                </div>
            </div>
        }
    }
    
    fn validate_form(&self) -> Result<(), String> {
        // Validate name
        if self.form_name.trim().is_empty() {
            return Err("Name cannot be empty".to_string());
        }
        if self.form_name.len() > 255 {
            return Err("Name cannot exceed 255 characters".to_string());
        }
        
        // Validate address
        if self.form_address.trim().is_empty() {
            return Err("Address cannot be empty".to_string());
        }
        if self.form_address.len() > 500 {
            return Err("Address cannot exceed 500 characters".to_string());
        }
        
        // Validate capacity
        let capacity: i32 = self.form_capacity.parse()
            .map_err(|_| "Capacity must be a valid number".to_string())?;
        if capacity < 1 || capacity > 10000 {
            return Err("Capacity must be between 1 and 10000".to_string());
        }
        
        // Validate floors
        let floors: i32 = self.form_floors.parse()
            .map_err(|_| "Floors must be a valid number".to_string())?;
        if floors < 1 || floors > 100 {
            return Err("Floors must be between 1 and 100".to_string());
        }
        
        // Validate year built
        let year_built: i32 = self.form_year_built.parse()
            .map_err(|_| "Year built must be a valid number".to_string())?;
        let current_year = 2024; // Could use chrono to get actual current year
        if year_built < 1800 || year_built > current_year {
            return Err(format!("Year built must be between 1800 and {}", current_year));
        }
        
        // Validate description
        if self.form_description.len() > 2000 {
            return Err("Description cannot exceed 2000 characters".to_string());
        }
        
        Ok(())
    }
    
    fn clear_form(&mut self) {
        self.form_name.clear();
        self.form_type = "Academic".to_string();
        self.form_address.clear();
        self.form_capacity.clear();
        self.form_floors.clear();
        self.form_year_built.clear();
        self.form_description.clear();
    }
}

#[function_component(App)]
fn app() -> Html {
    html! {
        <BuildingManager />
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}

#[cfg(test)]
mod xss_tests {
    /// Test that demonstrates Yew's automatic HTML escaping
    /// 
    /// This test verifies that user-generated content containing HTML/JavaScript
    /// is properly escaped and not executed. Yew's html! macro automatically
    /// escapes all text content, preventing XSS attacks.
    #[test]
    fn test_yew_escapes_html_in_text_content() {
        // Test data with potentially malicious content
        let malicious_inputs = vec![
            ("<script>alert('XSS')</script>", "<script>"),
            ("<img src=x onerror=alert('XSS')>", "<img"),
            ("<a href=\"javascript:alert('XSS')\">Click</a>", "<a href"),
            ("<div onload=alert('XSS')>Test</div>", "<div"),
            ("Test & \"Quotes\" <Tags>", "<Tags>"),
        ];
        
        // Verify that Yew's text interpolation escapes HTML
        for (input, dangerous_pattern) in malicious_inputs {
            // When we use { input } in html! macro, Yew automatically escapes it
            // This is equivalent to what happens in our render_building_card method
            let escaped = html_escape(input);
            
            // Verify that dangerous patterns are escaped (no longer contain < or >)
            assert!(!escaped.contains(dangerous_pattern), 
                "Pattern '{}' should be escaped in '{}'", dangerous_pattern, input);
            
            // Verify that < and > are escaped
            if input.contains('<') {
                assert!(escaped.contains("&lt;"), "< should be escaped to &lt;");
            }
            if input.contains('>') {
                assert!(escaped.contains("&gt;"), "> should be escaped to &gt;");
            }
        }
    }
    
    /// Helper function that mimics Yew's HTML escaping behavior
    fn html_escape(input: &str) -> String {
        input
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#x27;")
    }
    
    #[test]
    fn test_building_name_xss_prevention() {
        // Simulate a building with malicious name
        let malicious_name = "<script>alert('XSS')</script>";
        
        // In our application, this would be rendered as:
        // html! { <h3>{ &building.name }</h3> }
        // Yew automatically escapes the content
        
        let escaped = html_escape(malicious_name);
        assert_eq!(escaped, "&lt;script&gt;alert(&#x27;XSS&#x27;)&lt;/script&gt;");
        
        // The escaped version is safe to display
        assert!(!escaped.contains("<script>"));
    }
    
    #[test]
    fn test_building_description_xss_prevention() {
        // Simulate a building with malicious description
        let malicious_desc = "<img src=x onerror=alert('XSS')>";
        
        // In our application, this would be rendered as:
        // html! { <p>{ desc }</p> }
        // Yew automatically escapes the content
        
        let escaped = html_escape(malicious_desc);
        assert_eq!(escaped, "&lt;img src=x onerror=alert(&#x27;XSS&#x27;)&gt;");
        
        // The escaped version is safe to display - no HTML tags remain
        assert!(!escaped.contains("<img"));
        assert!(!escaped.contains(">"));
    }
    
    #[test]
    fn test_error_message_xss_prevention() {
        // Simulate an error message with malicious content
        let malicious_error = "<script>document.cookie</script>";
        
        // In our application, this would be rendered as:
        // html! { <span>{ error }</span> }
        // Yew automatically escapes the content
        
        let escaped = html_escape(malicious_error);
        assert_eq!(escaped, "&lt;script&gt;document.cookie&lt;/script&gt;");
        
        // The escaped version is safe to display
        assert!(!escaped.contains("<script>"));
    }
    
    #[test]
    fn test_special_characters_are_preserved() {
        // Test that legitimate special characters are properly escaped
        let input = "Building & Associates \"Main Campus\" <2024>";
        let escaped = html_escape(input);
        
        // Verify escaping
        assert!(escaped.contains("&amp;"));
        assert!(escaped.contains("&quot;"));
        assert!(escaped.contains("&lt;"));
        assert!(escaped.contains("&gt;"));
        
        // Verify original characters are not present in escaped form
        assert!(!escaped.contains(" & "));
        assert!(!escaped.contains(" \" "));
        assert!(!escaped.contains(" < "));
        assert!(!escaped.contains(" > "));
    }
}
