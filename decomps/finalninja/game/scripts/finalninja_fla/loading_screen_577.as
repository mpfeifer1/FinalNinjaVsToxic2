package finalninja_fla
{
   import com.nitrome.game.Transition;
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2136")]
   public dynamic class loading_screen_577 extends MovieClip
   {
      
      public var tt:Transition;
      
      public function loading_screen_577()
      {
         super();
         addFrameScript(0,this.frame1,9,this.frame10);
      }
      
      internal function frame10() : *
      {
         this.tt.doTween("clear");
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

