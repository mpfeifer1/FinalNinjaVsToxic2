package finalninja_fla
{
   import adobe.utils.*;
   import com.nitrome.engine_specific.Back;
   import com.nitrome.engine_specific.SkipStoryButton;
   import com.nitrome.game.FxToggle;
   import com.nitrome.game.Key;
   import com.nitrome.game.LevelChooserButton;
   import com.nitrome.game.MsgPanel;
   import com.nitrome.game.MusicToggle;
   import com.nitrome.game.PauseButton;
   import com.nitrome.game.PopUpHolder;
   import com.nitrome.game.Score;
   import com.nitrome.game.SoundManager;
   import com.nitrome.game.Transition;
   import com.nitrome.util.Lock;
   import flash.accessibility.*;
   import flash.desktop.*;
   import flash.display.*;
   import flash.errors.*;
   import flash.events.*;
   import flash.external.*;
   import flash.filters.*;
   import flash.geom.*;
   import flash.media.*;
   import flash.net.*;
   import flash.printing.*;
   import flash.profiler.*;
   import flash.sampler.*;
   import flash.system.*;
   import flash.text.*;
   import flash.text.engine.*;
   import flash.ui.*;
   import flash.utils.*;
   import flash.xml.*;
   
   [SWF(width="550",height="400",backgroundColor="#333333",frameRate="25")]
   public dynamic class MainTimeline extends MovieClip
   {
      
      public var score_panel:MovieClip;
      
      public var shaker:MovieClip;
      
      public var level_1:LevelChooserButton;
      
      public var level_2:LevelChooserButton;
      
      public var level_3:LevelChooserButton;
      
      public var level_4:LevelChooserButton;
      
      public var level_5:LevelChooserButton;
      
      public var level_6:LevelChooserButton;
      
      public var level_7:LevelChooserButton;
      
      public var level_8:LevelChooserButton;
      
      public var level_9:LevelChooserButton;
      
      public var curves_clip:MovieClip;
      
      public var pause_game_button:PauseButton;
      
      public var health_panel:MovieClip;
      
      public var alert_panel:MovieClip;
      
      public var cm:ContextMenu;
      
      public var fx_toggle:FxToggle;
      
      public var text_panel:MovieClip;
      
      public var sound_manager:SoundManager;
      
      public var tt:Transition;
      
      public var skip_story_button:SkipStoryButton;
      
      public var loading_clip:MovieClip;
      
      public var popup_holder:PopUpHolder;
      
      public var music_toggle:MusicToggle;
      
      public var info:TextField;
      
      public var enemy_health_panel:MovieClip;
      
      public var level_10:LevelChooserButton;
      
      public var level_11:LevelChooserButton;
      
      public var level_12:LevelChooserButton;
      
      public var level_13:LevelChooserButton;
      
      public var level_14:LevelChooserButton;
      
      public var boss_panel1:MovieClip;
      
      public var level_16:LevelChooserButton;
      
      public var level_17:LevelChooserButton;
      
      public var level_19:LevelChooserButton;
      
      public var msg_panel:MsgPanel;
      
      public var boss_panel2:MovieClip;
      
      public var level_15:LevelChooserButton;
      
      public var level_20:LevelChooserButton;
      
      public var level_18:LevelChooserButton;
      
      public var scroll_border:MovieClip;
      
      public var back:Back;
      
      public var game:Game;
      
      public function MainTimeline()
      {
         super();
         addFrameScript(2,this.frame3,5,this.frame6,10,this.frame11,20,this.frame21,30,this.frame31,40,this.frame41,50,this.frame51,60,this.frame61,70,this.frame71,80,this.frame81,90,this.frame91,100,this.frame101,110,this.frame111,121,this.frame122,130,this.frame131);
      }
      
      internal function frame71() : *
      {
         stop();
      }
      
      internal function frame81() : *
      {
         stop();
      }
      
      internal function frame91() : *
      {
         stop();
      }
      
      internal function frame11() : *
      {
         stop();
      }
      
      internal function frame101() : *
      {
         stage.quality = StageQuality.LOW;
         this.game = new Game(this.shaker.canvas,this.shaker,this.back);
         stop();
      }
      
      internal function frame3() : *
      {
         stop();
      }
      
      internal function frame6() : *
      {
         NitromeGame.transition = this.tt;
         Key.init(stage);
         Score.init();
         NitromeGame.init(this,"finalninja","jitsu_",20);
         this.cm = new ContextMenu();
         this.cm.hideBuiltInItems();
         this.contextMenu = this.cm;
         this.sound_manager = new SoundManager();
         this.sound_manager.x = -50;
         this.sound_manager.y = -50;
         addChild(this.sound_manager);
         gotoAndStop("nitrome");
      }
      
      internal function frame21() : *
      {
         stage.quality = StageQuality.LOW;
         Lock.urlLock(stage);
         stop();
      }
      
      internal function frame31() : *
      {
         stop();
      }
      
      internal function frame111() : *
      {
         this.game.clearAll();
         this.game = null;
         this.loading_clip.gotoAndStop("loading");
         gotoAndStop("game");
      }
      
      internal function frame122() : *
      {
         stop();
      }
      
      internal function frame41() : *
      {
         stop();
      }
      
      internal function frame131() : *
      {
         stop();
      }
      
      internal function frame51() : *
      {
         stop();
      }
      
      internal function frame61() : *
      {
         stop();
      }
   }
}

