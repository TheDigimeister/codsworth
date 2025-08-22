# Codsworth - Your Personal Assistant 🤖

Codsworth is an animated desktop personal assistant built in Rust that helps you manage productivity tasks with a friendly, interactive interface.

## Features

### 🎭 Animated Character
- **Codsworth Avatar**: A robot-like animated character that responds to your interactions
- **Dynamic Emotions**: Codsworth changes mood based on the conversation (Happy, Excited, Focused, Concerned, etc.)
- **Smooth Animations**: Breathing, speaking, listening, and thinking animations
- **Visual Feedback**: Eye blinking, mouth movements, and status indicators

### 💬 Interactive Chat Interface
- **Natural Language Processing**: Ask Codsworth about tasks, productivity tips, and scheduling
- **Conversation History**: View your chat history with Codsworth
- **Quick Actions**: Buttons for common requests
- **Intelligent Responses**: Context-aware replies based on your input

### ✅ Task Management
- **Create Tasks**: Quick task creation with titles and descriptions
- **Task Status**: Todo, In Progress, Completed, Cancelled
- **Priority Levels**: Low, Medium, High, Urgent with color coding
- **Due Dates**: Set and track deadlines
- **Statistics**: View completion rates and progress
- **Filtering**: Filter tasks by status and other criteria

### 🤖 Proactive Assistant
- **Smart Suggestions**: Codsworth proactively suggests actions based on your tasks
- **Overdue Alerts**: Get notified about overdue tasks
- **Productivity Tips**: Receive advice on time management and productivity techniques
- **Mood-Based Responses**: Codsworth's personality adapts to the situation

## Getting Started

### Prerequisites
- Rust (latest stable version)
- Windows, macOS, or Linux

### Installation
1. Clone the repository:
   ```bash
   git clone <your-repo-url>
   cd codsworth
   ```

2. Build and run:
   ```bash
   cargo run
   ```

## How to Use

### Basic Interaction
1. **Start a Conversation**: Type in the chat input at the bottom left
2. **Ask for Help**: Try phrases like:
   - "Create a new task"
   - "Show my tasks"
   - "Give me productivity tips"
   - "Help me organize my schedule"

### Task Management
1. **Quick Add**: Use the "Quick Add Task" field on the right panel
2. **View Tasks**: All tasks are displayed in the task list with their status
3. **Update Tasks**: Click checkboxes to mark complete, or use action buttons
4. **Filter Tasks**: Use the dropdown to filter by status

### Codsworth's Personality
- **Greetings**: Say "hello" or "hi" to start a conversation
- **Task Help**: Ask about creating, managing, or organizing tasks
- **Productivity**: Request tips on time management and productivity
- **Scheduling**: Get help with planning and time allocation

## Example Interactions

### Creating Tasks
```
You: "I need to finish my project report"
Codsworth: "I'd be happy to help you create a new task! What would you like to work on?"
```

### Getting Productivity Tips
```
You: "How can I be more productive?"
Codsworth: "Here's a productivity tip for you: Try the Pomodoro Technique: 25 minutes of focused work followed by a 5-minute break!"
```

### Task Status Updates
```
You: "Show my tasks"
Codsworth: "Here are your current tasks. Let me know if you'd like to update any of them!"
```

## Features in Detail

### Animation System
- **Real-time Animation**: 60fps smooth animations
- **Mood-Based Movement**: Different animation patterns for different moods
- **Speaking Animation**: Mouth movements sync with text responses
- **Idle Behavior**: Gentle breathing and occasional blinking

### Task Features
- **Priority Colors**: Visual indicators for task importance
- **Due Date Tracking**: See which tasks are overdue or due soon
- **Status Management**: Easy status updates with visual feedback
- **Statistics Dashboard**: Track your productivity over time

### AI Assistant Features
- **Context Awareness**: Remembers recent conversation
- **Personality Traits**: Configurable helpfulness, enthusiasm, and formality
- **Proactive Suggestions**: Offers help based on task status
- **Smart Responses**: Categorizes and responds appropriately to different request types

## Customization

### Personality Settings
You can modify Codsworth's personality in `src/assistant.rs`:
- `helpfulness`: 0.0 - 1.0 (how eager to help)
- `enthusiasm`: 0.0 - 1.0 (energy level)
- `formality`: 0.0 - 1.0 (casual to formal)
- `proactiveness`: 0.0 - 1.0 (how often to offer suggestions)

### Visual Customization
- Modify colors and animations in `src/ui.rs`
- Adjust animation timings in `src/animation.rs`
- Add custom fonts by placing them in `assets/fonts/`

## Architecture

### Core Modules
- **main.rs**: Application entry point and main window
- **assistant.rs**: AI personality and response generation
- **tasks.rs**: Task management and data structures
- **animation.rs**: Animation system and state management
- **ui.rs**: User interface rendering and interactions

### Dependencies
- **egui/eframe**: Modern GUI framework
- **serde**: Serialization for data persistence
- **chrono**: Date and time handling
- **uuid**: Unique task identifiers
- **tokio**: Async runtime (for future network features)

## Future Enhancements

### Planned Features
- **Data Persistence**: Save tasks and settings to disk
- **Calendar Integration**: Sync with external calendars
- **Reminder System**: Desktop notifications for tasks
- **Voice Interaction**: Speech recognition and text-to-speech
- **Plugin System**: Extensible functionality
- **Cloud Sync**: Backup and sync across devices
- **Advanced Analytics**: Detailed productivity insights
- **Custom Themes**: Multiple visual themes
- **Multi-language Support**: Localization

### Technical Improvements
- **Performance Optimization**: Better rendering and memory usage
- **Accessibility**: Screen reader support and keyboard navigation
- **Mobile Support**: Cross-platform mobile app
- **Web Version**: Browser-based interface
- **API Integration**: Connect with external productivity tools

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests if applicable
5. Submit a pull request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- Built with Rust and the excellent egui framework
- Inspired by classic personal assistant concepts
- Thanks to the Rust community for amazing libraries and tools

---

**Happy productivity with Codsworth! 🤖✨**
