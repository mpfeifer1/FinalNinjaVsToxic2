package finalninja_fla
{
   import adobe.utils.*;
   import com.nitrome.game.SoundManager;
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
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2187")]
   public dynamic class story_anim_579 extends MovieClip
   {
      
      public function story_anim_579()
      {
         super();
         addFrameScript(0,this.frame1,74,this.frame75,1374,this.frame1375);
      }
      
      internal function frame75() : *
      {
         NitromeGame.sound_manager.playMusicFadeIn(SoundManager.GAME);
      }
      
      internal function frame1() : *
      {
         NitromeGame.sound_manager.stopMusicFadeOut();
      }
      
      internal function frame1375() : *
      {
         NitromeGame.timeline.skip_story_button.clearListeners();
         NitromeGame.transition.doTween("game");
         stop();
      }
   }
}

