package finalninja_fla
{
   import adobe.utils.*;
   import com.nitrome.engine_specific.Back;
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
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2202")]
   public dynamic class vignette_601 extends MovieClip
   {
      
      public var back:Back;
      
      public var boss_bangs:MovieClip;
      
      public var bossrunaway:MovieClip;
      
      public function vignette_601()
      {
         super();
         addFrameScript(91,this.frame92,142,this.frame143,207,this.frame208);
      }
      
      internal function frame143() : *
      {
         this.bossrunaway.boss_bangs.stop();
      }
      
      internal function frame92() : *
      {
         this.boss_bangs.stop();
      }
      
      internal function frame208() : *
      {
         NitromeGame.timeline.skip_story_button.clearListeners();
         NitromeGame.transition.doTween("game");
         stop();
      }
   }
}

