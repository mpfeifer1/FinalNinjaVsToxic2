package finalninja_fla
{
   import adobe.utils.*;
   import com.nitrome.game.Score;
   import com.nitrome.game.ScoreTicker;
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
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1820")]
   public dynamic class score_counter_clip_479 extends MovieClip
   {
      
      public var ticker_buddha:ScoreTicker;
      
      public var ticker_cream:ScoreTicker;
      
      public var ticker_stealth:ScoreTicker;
      
      public var ticker_level:ScoreTicker;
      
      public var ticker_dodger:ScoreTicker;
      
      public var ticker_score:ScoreTicker;
      
      public function score_counter_clip_479()
      {
         super();
         addFrameScript(19,this.frame20);
      }
      
      internal function frame20() : *
      {
         this.ticker_stealth.setOnFinish("ticker_dodger",NitromeGame.bonus.dodger.value ? 1000 : 0,200);
         this.ticker_dodger.setOnFinish("ticker_buddha",NitromeGame.bonus.buddha.value ? 10000 : 0,2000);
         this.ticker_buddha.setOnFinish("ticker_cream",NitromeGame.bonus.cash_count.value == 0 ? 1000 : 0,200);
         this.ticker_cream.setOnFinish("ticker_level",NitromeGame.level_score,500);
         this.ticker_level.setOnFinish("ticker_score",Score.value,1000);
         this.ticker_stealth.startCount(NitromeGame.bonus.stealth.value ? 1000 : 0,200);
         stop();
      }
   }
}

