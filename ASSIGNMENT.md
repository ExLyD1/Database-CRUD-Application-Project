# Rules for the home assignment

> Verbatim copy of the lecturer's instructions (Moodle page). Do not edit. When anything in this project conflicts with this file, this file wins.

This document enlists the instructions for the home assignment.

## Submission format, environment and testing

By the submission, zip your whole (Cargo) project directory, without build files, i.e., delete target and everything before zipping except:

- Cargo.toml
- src directory
- compose.yaml
- docs directory containing
  - Requirements.md
  - Documentation.md
  - additional image files included in the documentation

During testing (only) the following two commands will be run :

- docker compose up to start the local DB
- cargo run to start the app

You are allowed to use the postgres and pgadmin4 docker images, and the postgres crate. If you need any other images/crates, ask us about them beforehand.

### Strict rules

There are some very strict rules, please pay careful attention to them, otherwise your home assignment will be graded as 0 points by default. You will get 0 points if:

- you don't submit your zip according to the above instructions by the deadline
- you use any crate/image than the aforementioned without approval
- your code does not compile
- your code leaves any Errors unhandled (i.e. no unwrap, ? in main, etc.)
- the program is only capable to do only a negligible subset of the requirements.
- the documentation is missing or practically empty
- your code has a trivial SQL injection vulnerability (i.e., you concatenate SQL queries with user input instead of using $1, $2, etc.)

Since the DB is local and keeping the credentials safe is not a priority for this submission, there is no need to put them in an env file, you can just leave them as constants in the code.

## General suggestions

There are a few suggestions, which could help your team, but they are not required:

- git & GitHub (or any alternative) are your friend for collaboration.
- If you use appropriately formatted comments, rustdoc can help with generating technical documentation. There is no direct markdown output, but there are some tools to convert the JSON output to markdown, which you can put into your documentation.
- If a function does not fit your screen, it is a good indicator to split it into multiple functions.
- If a function receives 4+ arguments, it could be an indicator, that you need to define a struct.
- While it is natural to split up your code into plenty of functions, it might be a good idea to organize functions into modules.
- Most topics require some initial data to be present in the DB. Prepare a DB that has all this data, generate an SQL dump of it, and have an initialize_db function in a separate file, that send that dump verbatim at the beginning of each run if the DB is empty.
- As per usual, use meaningful identifiers.
- Pay attention to proper indenting or just set up a code formatter to run on save/commit, or run it regularly manually.
- Try to have a consistent style in the code even if multiple people are writing it. That includes naming, but also structure. It is not nice for example if very similar user-functions handle the Result types differently (e.g., athlete-related functions use if let Ok(thingie) = ..., but coach-related functions by another team-member use match)
- If the teams size decreased from 4, indicate clearly in the Requirements.md file, which features are kept and which are left out.
- Don't leave this to the last 3 days. This is a lot of work, and don't underestimate the overhead of working in a team.
- Test everything carefully.
- Make it funny. While this is a uni assignment, a joke, an easter-egg, etc. here and there never hurt anybody zwinkernd

## Documentation

The documentation should have the following chapters:

- Changes - if you made any changes since the accepted requirements doc, state what and why.
- Database
  - ER diagram - with explanation if needed
  - Integrity - brief list of integrity constraints, and how they are enforced on the DB level (ON DELETE decisions, CHECKs, triggers, domains, etc. if you have them), or if they are passed to application code.
  - Anything else you feel worth to mention.
- Application
  - General structure - how the code is organized
  - Integrity - show the parts where the application takes responsibility
  - Anything else you want to highlight
  - User manual - if needed, but better if the application is self-evident to use.
- Teamwork
  - Who did what
  - Lessons learned - what took the most time, what did you learn, what would you do now differently. Per person / per team level.

Generally, the rule of "less is sometimes more" applies here. There is no additional value in 3 pages of bloat explanation. Be straight to the point. Consider this more as a reference than a well-written book.

## IRL Presentation

Some info about the presentations in January:

- Each team should take roughly 30 min.
- All team members must be present. In case of an emergency, contact me beforehand.
- You will have 5 minutes to "sell me" your application. Just talking and live demo is fine, but if you feel better, you can make a ppt, prepare a video beforehand, etc.
- I'll ask you to do this and that with your program, you can use your own computer for that.
- I'll ask about code snippets, what they do, why they are like this and not some other way, and if specification would change like this&that, how would a code need to be changed.
- You will not need to change the code right there, but should be able to explain how you would change it.
- Very important: I will not necessarily ask the person who wrote that particular function. Each member of the team should have a full understanding of the whole code.

My main goal in this exam will be to see if:

- the program can do everything previously agreed upon
- the members "own" the code, i.e., understand it, and have the ability to change it

If I get a "yes" answer to all of those questions quickly, everyone can leave with full points in ~15 minutes.

Zuletzt geändert: Sonntag, 13. Dezember 2026, 13:28
